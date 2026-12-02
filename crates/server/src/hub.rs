//! The director's task: the connection tasks seen as one
//! [`Transport`] ([`Links`]), and the loop that steps the director at the
//! game's rate.

use std::collections::BTreeMap;
use std::time::Duration;

use shuyi_net::director::{Director, DirectorStats};
use shuyi_net::room::wire::Frame;
use shuyi_net::room::{Outbox, RoomGame};
use shuyi_net::{Channel, DisconnectReason, NetEvent, NetStats, PeerId, SendError, Transport};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{MissedTickBehavior, interval};

/// The most steps one wake of the loop runs; the rest are skipped.
const STEPS_A_WAKE: u64 = 3;

/// Between two count lines in the log.
const COUNT_EVERY: Duration = Duration::from_secs(60);

/// What the director's task sends a connection task.
#[derive(Debug)]
pub(crate) enum Out {
    /// A frame's bytes, to send as a binary message.
    Frame(Vec<u8>),
    /// Close the link after the frames before this. The task keeps the
    /// sender of its kill signal until it has closed.
    Close(oneshot::Sender<()>),
}

/// What a connection task tells the director's task.
#[derive(Debug)]
pub(crate) enum Inbound {
    /// A player linked: its queue, and the sender whose drop ends its task
    /// at once.
    Connected {
        peer: PeerId,
        out: mpsc::Sender<Out>,
        kill: oneshot::Sender<()>,
    },
    /// A binary message from a player.
    Message { peer: PeerId, bytes: Vec<u8> },
    /// A player's link ended on its own.
    Gone {
        peer: PeerId,
        reason: DisconnectReason,
    },
}

/// A linked player.
#[derive(Debug)]
struct Link {
    out: mpsc::Sender<Out>,
    kill: oneshot::Sender<()>,
}

/// The connection tasks as a [`Transport`]: what the director sees, so it
/// never knows about sockets. A send that finds a player's queue full
/// cuts it, as a player that stopped reading.
#[derive(Debug)]
pub(crate) struct Links {
    inbound: mpsc::Receiver<Inbound>,
    open: BTreeMap<PeerId, Link>,
    /// Events made here: cuts and closes, told at the next poll.
    events: Vec<NetEvent>,
    stats: NetStats,
    /// Players cut for a full queue.
    pub(crate) cuts: u64,
}

impl Links {
    pub(crate) fn new(inbound: mpsc::Receiver<Inbound>) -> Self {
        Self {
            inbound,
            open: BTreeMap::new(),
            events: Vec::new(),
            stats: NetStats::new(),
            cuts: 0,
        }
    }

    /// Every linked player.
    pub(crate) fn peers(&self) -> Vec<PeerId> {
        self.open.keys().copied().collect()
    }
}

impl Transport for Links {
    fn send(&mut self, peer: PeerId, _channel: Channel, bytes: &[u8]) -> Result<(), SendError> {
        let Some(link) = self.open.get(&peer) else {
            return Err(SendError::Closed(peer));
        };
        match link.out.try_send(Out::Frame(bytes.to_vec())) {
            Ok(()) => {
                self.stats.record_sent(bytes.len());
                Ok(())
            }
            Err(TrySendError::Full(_)) => {
                // Dropping the link's kill sender ends its task at once.
                self.open.remove(&peer);
                self.cuts += 1;
                self.events.push(NetEvent::Disconnected {
                    peer,
                    reason: DisconnectReason::TimedOut,
                });
                Err(SendError::Closed(peer))
            }
            Err(TrySendError::Closed(_)) => {
                // Its task ended; its `Gone` is on the way, and finds no link.
                self.open.remove(&peer);
                self.events.push(NetEvent::Disconnected {
                    peer,
                    reason: DisconnectReason::Closed,
                });
                Err(SendError::Closed(peer))
            }
        }
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        let mut events = core::mem::take(&mut self.events);
        while let Ok(inbound) = self.inbound.try_recv() {
            match inbound {
                Inbound::Connected { peer, out, kill } => {
                    self.open.insert(peer, Link { out, kill });
                    events.push(NetEvent::Connected(peer));
                }
                Inbound::Message { peer, bytes } => {
                    if self.open.contains_key(&peer) {
                        self.stats.record_received(bytes.len());
                        events.push(NetEvent::Message {
                            peer,
                            channel: Channel::Reliable,
                            bytes,
                        });
                    }
                }
                Inbound::Gone { peer, reason } => {
                    if self.open.remove(&peer).is_some() {
                        events.push(NetEvent::Disconnected { peer, reason });
                    }
                }
            }
        }
        events
    }

    fn disconnect(&mut self, peer: PeerId) {
        if let Some(Link { out, kill }) = self.open.remove(&peer) {
            // After its frames; when its queue is full, the failed send
            // drops the kill sender, which cuts it at once.
            let _ = out.try_send(Out::Close(kill));
            self.events.push(NetEvent::Disconnected {
                peer,
                reason: DisconnectReason::Closed,
            });
        }
    }

    fn stats(&self) -> NetStats {
        self.stats
    }
}

/// The steps run since the start and those skipped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Clock {
    /// Steps due so far, run or skipped.
    done: u64,
    /// Steps skipped.
    pub(crate) skipped: u64,
}

impl Clock {
    /// How many steps to run now, `elapsed` after the start, at
    /// `per_second` steps a second: those due since the last call, at most
    /// [`STEPS_A_WAKE`]; the rest are counted as skipped and never run.
    pub(crate) fn due(&mut self, elapsed: Duration, per_second: u32) -> u64 {
        // A step is due at its time, to the nearest nanosecond's rounding:
        // a timer on time is not a step late.
        let half = 500_000_000;
        let steps = (elapsed.as_nanos() * u128::from(per_second) + half) / 1_000_000_000;
        let due = u64::try_from(steps).unwrap_or(u64::MAX);
        let behind = due.saturating_sub(self.done);
        let run = behind.min(STEPS_A_WAKE);
        self.skipped += behind - run;
        self.done = self.done.max(due);
        run
    }
}

/// The director's counts, published after each wake for `/stats`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Snapshot {
    pub(crate) director: DirectorStats,
    pub(crate) skipped: u64,
    pub(crate) cuts: u64,
    pub(crate) bytes_sent: u64,
}

/// Runs one step of the director over `links`: hands it what the links
/// saw, steps it, sends what it wrote and closes whom it let go.
fn step<G: RoomGame + Clone>(director: &mut Director<G>, links: &mut Links, out: &mut Outbox) {
    for event in links.poll() {
        director.on_event(event);
    }
    director.step(out);
    for (peer, frame) in &out.frames {
        // A send that fails cut the player: the director hears at the next
        // step.
        let _ = links.send(*peer, Channel::Reliable, &frame.encode());
    }
    for peer in &out.drop {
        links.disconnect(*peer);
    }
    out.clear();
}

/// Steps `director` at `G::STEPS_PER_SECOND` until `stop` turns true, then
/// sends every player `Closing` and closes it.
pub(crate) async fn direct<G: RoomGame + Clone>(
    mut director: Director<G>,
    mut links: Links,
    mut stop: watch::Receiver<bool>,
    publish: watch::Sender<Snapshot>,
    connections: impl Fn() -> usize,
) {
    let period = Duration::from_secs(1) / G::STEPS_PER_SECOND;
    let mut wake = interval(period);
    wake.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let start = wake.tick().await;
    let mut clock = Clock::default();
    let mut out = Outbox::new();
    let mut next_count = start + COUNT_EVERY;
    loop {
        tokio::select! {
            _ = stop.wait_for(|stopping| *stopping) => break,
            now = wake.tick() => {
                for _ in 0..clock.due(now - start, G::STEPS_PER_SECOND) {
                    step(&mut director, &mut links, &mut out);
                }
                let snapshot = Snapshot {
                    director: director.stats(),
                    skipped: clock.skipped,
                    cuts: links.cuts,
                    bytes_sent: links.stats().bytes_out(),
                };
                publish.send_replace(snapshot);
                if now >= next_count {
                    next_count += COUNT_EVERY;
                    log::info!(
                        "connections {}, rooms {}, humans {}, bytes sent {}",
                        connections(),
                        snapshot.director.rooms,
                        snapshot.director.humans,
                        snapshot.bytes_sent,
                    );
                }
            }
        }
    }
    let closing = Frame::Closing.encode();
    for peer in links.peers() {
        let _ = links.send(peer, Channel::Reliable, &closing);
        links.disconnect(peer);
    }
}

#[cfg(test)]
mod tests;
