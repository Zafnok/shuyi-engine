//! The server's run: the state its tasks share, the accept loop, the stop
//! signals, and `/healthz` and `/stats`.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use shuyi_core::Made;
use shuyi_net::director::Director;
use shuyi_net::room::RoomGame;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::config::ServerConfig;
use crate::http;
use crate::hub::{self, Inbound, Links, Snapshot};
use crate::limits::Admission;
use crate::{ServerError, conn};

/// The messages from the connection tasks waiting for the director's.
const INBOUND: usize = 1024;

/// The longest a stop waits for the players' links to close.
const FLUSH_TIME: Duration = Duration::from_secs(2);

/// A player's read buffer: its messages are short.
const READ_BUFFER: usize = 4096;

/// What every task of a server reads.
pub(crate) struct Shared {
    pub(crate) config: ServerConfig,
    pub(crate) admission: Arc<Admission>,
    pub(crate) inbound: mpsc::Sender<Inbound>,
    pub(crate) next_peer: AtomicU32,
    pub(crate) ws_config: WebSocketConfig,
    made: Made,
    started: Instant,
    stop: watch::Receiver<bool>,
    snapshot: watch::Receiver<Snapshot>,
    playing: Arc<AtomicUsize>,
}

/// Counts a player's link while it lives.
pub(crate) struct Playing(Arc<AtomicUsize>);

impl Drop for Playing {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Shared {
    /// Whether the server is stopping.
    pub(crate) fn stopping(&self) -> bool {
        *self.stop.borrow()
    }

    /// Counts a player's link until the guard drops.
    pub(crate) fn playing(&self) -> Playing {
        self.playing.fetch_add(1, Ordering::Relaxed);
        Playing(Arc::clone(&self.playing))
    }

    /// `/healthz`'s answer.
    pub(crate) fn health(&self) -> Vec<u8> {
        if self.stopping() {
            http::text("503 Service Unavailable", "shutting-down")
        } else {
            http::text("200 OK", "ok")
        }
    }

    /// `/stats`' answer: the fields the crate's docs list.
    pub(crate) fn stats(&self) -> Vec<u8> {
        let snapshot = *self.snapshot.borrow();
        let director = snapshot.director;
        let refused = director.refused;
        let stats = Stats {
            engine: env!("CARGO_PKG_VERSION"),
            made: MadeJson {
                engine: &self.made.engine,
                game: &self.made.game,
                content: self.made.content.to_string(),
            },
            uptime_s: self.started.elapsed().as_secs(),
            connections: self.admission.open(),
            skipped_steps: snapshot.skipped,
            queue_cuts: snapshot.cuts,
            bytes_sent: snapshot.bytes_sent,
            director: DirectorJson {
                rooms: director.rooms,
                humans: director.humans,
                bots: director.bots,
                watchers: director.watchers,
                peers: director.peers,
                refused: RefusedJson {
                    other_build: refused.other_build,
                    busy: refused.busy,
                    protocol: refused.protocol,
                    flood: refused.flood,
                    desynced: refused.desynced,
                },
            },
        };
        let body = serde_json::to_string(&stats).unwrap_or_default();
        http::response("200 OK", "application/json", &body)
    }
}

#[derive(Serialize)]
struct Stats<'a> {
    engine: &'a str,
    made: MadeJson<'a>,
    uptime_s: u64,
    connections: usize,
    skipped_steps: u64,
    queue_cuts: u64,
    bytes_sent: u64,
    director: DirectorJson,
}

#[derive(Serialize)]
struct MadeJson<'a> {
    engine: &'a str,
    game: &'a str,
    content: String,
}

#[derive(Serialize)]
struct DirectorJson {
    rooms: usize,
    humans: usize,
    bots: usize,
    watchers: usize,
    peers: usize,
    refused: RefusedJson,
}

#[derive(Serialize)]
struct RefusedJson {
    other_build: u64,
    busy: u64,
    protocol: u64,
    flood: u64,
    desynced: u64,
}

/// Serves `game` on `listener` until `stop` turns true.
pub(crate) async fn serve<G: RoomGame + Clone>(
    config: ServerConfig,
    game: G,
    listener: std::net::TcpListener,
    addr: SocketAddr,
    stop: Arc<watch::Sender<bool>>,
) -> Result<(), ServerError> {
    let listener = TcpListener::from_std(listener).map_err(ServerError::Runtime)?;
    let made = game.made();
    let director = Director::new(config.director(), game, made.clone(), seed());
    let (inbound, inbound_rx) = mpsc::channel(INBOUND);
    let (publish, snapshot) = watch::channel(Snapshot::default());
    let max = usize::try_from(config.max_msg_bytes()).unwrap_or(usize::MAX);
    let ws_config = WebSocketConfig::default()
        .read_buffer_size(READ_BUFFER)
        .max_message_size(Some(max))
        .max_frame_size(Some(max));
    let shared = Arc::new(Shared {
        admission: Admission::new(config.max_conns(), config.per_ip()),
        config,
        inbound,
        next_peer: AtomicU32::new(1),
        ws_config,
        made,
        started: Instant::now(),
        stop: stop.subscribe(),
        snapshot,
        playing: Arc::new(AtomicUsize::new(0)),
    });
    // The port only: a log line names no address, the server's own neither.
    log::info!(
        "listening on port {} for {} (engine {}), plain WebSocket",
        addr.port(),
        shared.made.game,
        shared.made.engine
    );
    let accepting = tokio::spawn(accept(listener, Arc::clone(&shared)));
    let signals = tokio::spawn(signals(Arc::clone(&stop)));
    let admission = Arc::clone(&shared.admission);
    hub::direct(
        director,
        Links::new(inbound_rx),
        stop.subscribe(),
        publish,
        move || admission.open(),
    )
    .await;
    log::info!("stopping: closing every player's link");
    let deadline = Instant::now() + FLUSH_TIME;
    while shared.playing.load(Ordering::Relaxed) > 0 && Instant::now() < deadline {
        sleep(Duration::from_millis(20)).await;
    }
    accepting.abort();
    signals.abort();
    log::info!("stopped");
    Ok(())
}

/// Accepts sockets, each served by a task of its own.
async fn accept(listener: TcpListener, shared: Arc<Shared>) {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                tokio::spawn(conn::serve(stream, addr.ip(), Arc::clone(&shared)));
            }
            // Out of descriptors, say: wait, rather than spin.
            Err(_) => sleep(Duration::from_millis(100)).await,
        }
    }
}

/// Turns `stop` true at a SIGTERM (on Unix) or a Ctrl-C.
async fn signals(stop: Arc<watch::Sender<bool>>) {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                term.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
    stop.send_replace(true);
}

/// The director's seed: the clock's, read here, in the I/O.
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            since.as_secs() ^ (u64::from(since.subsec_nanos()) << 32)
        })
}
