use std::time::Duration;

use shuyi_net::{Channel, DisconnectReason, NetEvent, PeerId, SendError, Transport};
use tokio::sync::{mpsc, oneshot};

use super::*;

/// A step of 1/15 of a second, and `n` of them.
fn steps(n: u64) -> Duration {
    Duration::from_secs(n) / 15
}

#[test]
fn the_clock_runs_the_steps_due() {
    let mut clock = Clock::default();
    assert_eq!(clock.due(Duration::ZERO, 15), 0);
    assert_eq!(clock.due(steps(1), 15), 1);
    // On time to the nanosecond's rounding, not a step late.
    assert_eq!(
        clock.due(steps(2).saturating_sub(Duration::from_nanos(1)), 15),
        1
    );
    assert_eq!(clock.due(steps(2), 15), 0);
    // Woken three steps later: all three run.
    assert_eq!(clock.due(steps(5), 15), 3);
    assert_eq!(clock.skipped, 0);
    // Woken ten steps later: three run, seven are skipped and never run.
    assert_eq!(clock.due(steps(15), 15), 3);
    assert_eq!(clock.skipped, 7);
    assert_eq!(clock.due(steps(15), 15), 0);
    assert_eq!(clock.due(steps(16), 15), 1);
    assert_eq!(clock.skipped, 7);
}

#[test]
fn the_clock_counts_a_long_run_in_whole_steps() {
    let mut clock = Clock::default();
    let mut run = 0;
    for second in 1..=3600_u64 {
        run += clock.due(Duration::from_secs(second), 60);
    }
    assert_eq!(run + clock.skipped, 3600 * 60);
    assert_eq!(clock.skipped, 3600 * (60 - 3));
}

/// A link's both ends, as a connection task holds them.
fn link(
    links: &mut Links,
    inbound: &mpsc::Sender<Inbound>,
    peer: u32,
    queue: usize,
) -> (mpsc::Receiver<Out>, oneshot::Receiver<()>) {
    let (out, out_rx) = mpsc::channel(queue);
    let (kill, kill_rx) = oneshot::channel();
    inbound
        .try_send(Inbound::Connected {
            peer: PeerId(peer),
            out,
            kill,
        })
        .expect("room");
    assert_eq!(links.poll(), [NetEvent::Connected(PeerId(peer))]);
    (out_rx, kill_rx)
}

#[test]
fn a_full_queue_cuts_its_player() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (_out, mut kill) = link(&mut links, &inbound, 1, 2);
    assert_eq!(links.send(PeerId(1), Channel::Reliable, b"a"), Ok(()));
    assert_eq!(links.send(PeerId(1), Channel::Reliable, b"b"), Ok(()));
    assert_eq!(
        links.send(PeerId(1), Channel::Reliable, b"c"),
        Err(SendError::Closed(PeerId(1)))
    );
    assert_eq!(links.cuts, 1);
    // Its task is told at once, and the director at the next poll.
    assert!(kill.try_recv().is_err());
    assert_eq!(
        links.poll(),
        [NetEvent::Disconnected {
            peer: PeerId(1),
            reason: DisconnectReason::TimedOut
        }]
    );
    assert_eq!(links.stats().messages_out(), 2);
    // What it sent after is not heard.
    inbound
        .try_send(Inbound::Message {
            peer: PeerId(1),
            bytes: vec![1],
        })
        .expect("room");
    assert_eq!(links.poll(), []);
}

#[test]
fn a_close_comes_after_the_frames() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let (mut out, mut kill) = link(&mut links, &inbound, 1, 4);
    links
        .send(PeerId(1), Channel::Reliable, b"bye")
        .expect("sent");
    links.disconnect(PeerId(1));
    assert!(matches!(out.try_recv(), Ok(Out::Frame(bytes)) if bytes == b"bye"));
    let Ok(Out::Close(keep)) = out.try_recv() else {
        panic!("a close");
    };
    // The task holds its own kill signal until it has closed.
    assert!(matches!(
        kill.try_recv(),
        Err(oneshot::error::TryRecvError::Empty)
    ));
    drop(keep);
    assert_eq!(
        links.poll(),
        [NetEvent::Disconnected {
            peer: PeerId(1),
            reason: DisconnectReason::Closed
        }]
    );
    // Its task's own end is not told twice.
    inbound
        .try_send(Inbound::Gone {
            peer: PeerId(1),
            reason: DisconnectReason::Closed,
        })
        .expect("room");
    assert_eq!(links.poll(), []);
}

#[test]
fn a_players_messages_and_end_reach_the_director() {
    let (inbound, inbound_rx) = mpsc::channel(8);
    let mut links = Links::new(inbound_rx);
    let _ends = link(&mut links, &inbound, 7, 4);
    for inbound_msg in [
        Inbound::Message {
            peer: PeerId(7),
            bytes: vec![0x81],
        },
        Inbound::Gone {
            peer: PeerId(7),
            reason: DisconnectReason::TimedOut,
        },
    ] {
        inbound.try_send(inbound_msg).expect("room");
    }
    assert_eq!(
        links.poll(),
        [
            NetEvent::Message {
                peer: PeerId(7),
                channel: Channel::Reliable,
                bytes: vec![0x81]
            },
            NetEvent::Disconnected {
                peer: PeerId(7),
                reason: DisconnectReason::TimedOut
            }
        ]
    );
    assert_eq!(links.stats().bytes_in(), 1);
    assert_eq!(
        links.send(PeerId(7), Channel::Reliable, b"late"),
        Err(SendError::Closed(PeerId(7)))
    );
}
