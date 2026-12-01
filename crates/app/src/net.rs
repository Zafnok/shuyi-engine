//! A WebSocket client for a game's online play (ADR-0155),
//! behind the `net` feature: [`WsClient`] talks to a server over `ws://`
//! or `wss://` in binary messages, and knows nothing of `shuyi-net`. The
//! front door `shuyi` adapts it to `shuyi_net::Transport` (`shuyi::net::connect`).
//!
//! On a desktop, the client runs `tungstenite` on a thread of its own,
//! joined to the game's by channels: [`WsClient::connect`] returns at once,
//! and the game reads what happened with [`WsClient::poll`], once a frame.
//! `wss://` is TLS by rustls, with the system's trusted roots. On the web
//! [`WsClient::connect`] is [`ConnectError::Unsupported`] until the
//! browser's own WebSocket takes its place.
//!
//! ```no_run
//! use shuyi_app::net::{WsClient, WsEvent, WsOptions};
//!
//! let mut client = WsClient::connect("ws://127.0.0.1:7000/play", WsOptions::new())?;
//! client.send(b"hello")?; // waits for the link to open, then goes
//! for event in client.poll() {
//!     match event {
//!         WsEvent::Open => {}
//!         WsEvent::Binary(bytes) => assert!(!bytes.is_empty()),
//!         WsEvent::Closed(why) => eprintln!("closed: {why}"),
//!         _ => {}
//!     }
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use core::fmt;
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
use native as imp;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as imp;

/// How a [`WsClient`] connects (ADR-0039: a new option is a new `with_`).
///
/// ```
/// use std::time::Duration;
/// use shuyi_app::net::WsOptions;
///
/// let options = WsOptions::new().with_connect_timeout(Duration::from_secs(2));
/// assert_eq!(options.connect_timeout(), Duration::from_secs(2));
/// assert_eq!(options.outbound_cap(), WsOptions::DEFAULT_OUTBOUND_CAP);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WsOptions {
    connect_timeout: Duration,
    outbound_cap: usize,
    test_roots: Vec<Vec<u8>>,
}

impl WsOptions {
    /// The connect timeout of [`WsOptions::new`]: 5 seconds.
    pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
    /// The outbound cap of [`WsOptions::new`]: 1 MiB.
    pub const DEFAULT_OUTBOUND_CAP: usize = 1 << 20;

    /// The defaults: a connect timeout of 5 seconds, an outbound cap of
    /// 1 MiB, and only the system's trusted roots.
    #[must_use]
    pub fn new() -> Self {
        Self {
            connect_timeout: Self::DEFAULT_CONNECT_TIMEOUT,
            outbound_cap: Self::DEFAULT_OUTBOUND_CAP,
            test_roots: Vec::new(),
        }
    }

    /// How long the connect may take, from the name's lookup to the
    /// WebSocket's handshake; past it the client closes with
    /// [`WsClose::TimedOut`].
    #[must_use]
    pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// The most bytes of messages sent and not yet written to the socket;
    /// a send past it is [`WsError::Full`], and a message longer than it
    /// [`WsError::TooLarge`].
    #[must_use]
    pub fn with_outbound_cap(mut self, bytes: usize) -> Self {
        self.outbound_cap = bytes;
        self
    }

    /// Trusts one more root certificate, in DER, beside the system's: for
    /// tests against a server with a certificate of their own. A shipped
    /// game trusts the system's roots alone.
    #[must_use]
    pub fn with_test_root(mut self, der: Vec<u8>) -> Self {
        self.test_roots.push(der);
        self
    }

    /// How long the connect may take.
    pub fn connect_timeout(&self) -> Duration {
        self.connect_timeout
    }

    /// The most bytes waiting to go out.
    pub fn outbound_cap(&self) -> usize {
        self.outbound_cap
    }

    /// The roots trusted beside the system's, in DER.
    pub fn test_roots(&self) -> &[Vec<u8>] {
        &self.test_roots
    }
}

impl Default for WsOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// What a [`WsClient`] saw since the last [`WsClient::poll`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsEvent {
    /// The link is open: the handshake is done, and sends go out.
    Open,
    /// A message from the server. A text message comes as its UTF-8 bytes.
    Binary(Vec<u8>),
    /// The link is gone, and nothing more comes: the last event.
    Closed(WsClose),
}

/// Why a [`WsClient`]'s link is gone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsClose {
    /// Either end closed it, or the client was dropped.
    Normal,
    /// The server refused the connection, or its WebSocket upgrade.
    Refused,
    /// The connect took longer than [`WsOptions::connect_timeout`].
    TimedOut,
    /// The network or the TLS failed, in its own words.
    Error(String),
}

impl fmt::Display for WsClose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normal => f.write_str("closed"),
            Self::Refused => f.write_str("the server refused the connection"),
            Self::TimedOut => f.write_str("the connect timed out"),
            Self::Error(error) => f.write_str(error),
        }
    }
}

/// Why [`WsClient::send`] sent nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WsError {
    /// The link is closed, or [`WsClient::close`] was called.
    Closed,
    /// The message doesn't fit in what [`WsOptions::outbound_cap`] leaves:
    /// the socket hasn't taken what was sent before.
    Full {
        /// The message's length, in bytes.
        len: usize,
        /// The bytes left under the cap.
        room: usize,
    },
    /// The message is longer than [`WsOptions::outbound_cap`]: it never
    /// fits.
    TooLarge {
        /// The message's length, in bytes.
        len: usize,
        /// The cap, in bytes.
        max: usize,
    },
}

impl fmt::Display for WsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("the link is closed"),
            Self::Full { len, room } => write!(
                f,
                "a message of {len} bytes is over the {room} bytes of room left to send"
            ),
            Self::TooLarge { len, max } => {
                write!(f, "a message of {len} bytes is over the cap of {max} bytes")
            }
        }
    }
}

impl std::error::Error for WsError {}

/// Why [`WsClient::connect`] made no client. A server that refuses or
/// doesn't answer is a [`WsEvent::Closed`] later, not this.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConnectError {
    /// This platform has no WebSocket client yet (the web, for now).
    Unsupported,
    /// The URL isn't a `ws://` or `wss://` URL with a host, in its own words.
    InvalidUrl(String),
    /// The system wouldn't start the client's thread.
    Thread(String),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("this platform has no WebSocket client"),
            Self::InvalidUrl(why) => write!(f, "not a WebSocket URL: {why}"),
            Self::Thread(why) => write!(f, "the client's thread didn't start: {why}"),
        }
    }
}

impl std::error::Error for ConnectError {}

/// What a [`WsClient`] has carried, counted from its start: what was
/// handed to [`WsClient::send`], and what [`WsClient::poll`] handed back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct WsStats {
    bytes_out: u64,
    bytes_in: u64,
    messages_out: u64,
    messages_in: u64,
}

impl WsStats {
    /// The bytes of the messages sent.
    pub const fn bytes_out(&self) -> u64 {
        self.bytes_out
    }

    /// The bytes of the messages received.
    pub const fn bytes_in(&self) -> u64 {
        self.bytes_in
    }

    /// How many messages were sent.
    pub const fn messages_out(&self) -> u64 {
        self.messages_out
    }

    /// How many messages were received.
    pub const fn messages_in(&self) -> u64 {
        self.messages_in
    }
}

/// A length as a count: `usize` is at most 64 bits on every target.
fn widen(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// A WebSocket client: one link to a server, carrying binary messages.
///
/// It lives on the game's thread; on a desktop the socket is on a thread
/// of the client's own, which ends with the link. Dropping the client
/// closes the socket and joins that thread, except while the connect still
/// waits on the network: then the thread ends on its own, by the connect
/// timeout, and the drop doesn't wait for it.
#[derive(Debug)]
pub struct WsClient {
    inner: imp::Client,
    stats: WsStats,
    /// Closed, or [`WsClient::close`] called: sends are refused.
    ended: bool,
}

impl WsClient {
    /// Starts a connect to `url`, `ws://` or `wss://`, and returns at once:
    /// [`WsEvent::Open`] comes when the link is open, or
    /// [`WsEvent::Closed`] with why it failed, within
    /// [`WsOptions::connect_timeout`].
    pub fn connect(url: &str, options: WsOptions) -> Result<Self, ConnectError> {
        Ok(Self {
            inner: imp::Client::connect(url, options)?,
            stats: WsStats::default(),
            ended: false,
        })
    }

    /// Sends `bytes` as one binary message. Before the link opens it
    /// waits, and goes once it does. Nothing is sent on an error.
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), WsError> {
        if self.ended {
            return Err(WsError::Closed);
        }
        self.inner.send(bytes)?;
        self.stats.messages_out += 1;
        self.stats.bytes_out += widen(bytes.len());
        Ok(())
    }

    /// What happened since the last poll, oldest first. After
    /// [`WsEvent::Closed`], nothing more.
    pub fn poll(&mut self) -> Vec<WsEvent> {
        let events = self.inner.poll();
        for event in &events {
            match event {
                WsEvent::Binary(bytes) => {
                    self.stats.messages_in += 1;
                    self.stats.bytes_in += widen(bytes.len());
                }
                WsEvent::Closed(_) => self.ended = true,
                WsEvent::Open => {}
            }
        }
        events
    }

    /// Closes the link: what was sent before goes first, then the close.
    /// [`WsEvent::Closed`] with [`WsClose::Normal`] follows once the server
    /// answers, or within 2 seconds when it doesn't (or takes nothing more),
    /// and sends from now on are [`WsError::Closed`]. Before the link opens
    /// the connect is given up and its sends dropped: the next poll is
    /// [`WsEvent::Closed`].
    pub fn close(&mut self) {
        if !self.ended {
            self.ended = true;
            self.inner.close();
        }
    }

    /// What this client has carried.
    pub fn stats(&self) -> WsStats {
        self.stats
    }
}
