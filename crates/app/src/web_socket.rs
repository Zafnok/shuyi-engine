//! A WebSocket on the web: the browser's own, through the `shuyi_net`
//! miniquad plugin in `crates/cli/web/net.js` (our own code, loaded by
//! `crates/cli/web/index.html`). A page can't listen on a socket, only dial
//! out. The live link's page dials out on it to `shuyi attach --serve`
//! (ticket 2522); ticket 1142 adds binary messages for a game's online play.
//!
//! The plugin keeps each socket's received messages in a queue, up to
//! 64 MiB, and closes the socket past it. Nothing here waits: a frame reads
//! what came and sends what it has.

/// The plugin's version, which the JS loader compares with the `VERSION`
/// in `crates/cli/web/net.js` (a `shuyi-cli` test keeps them equal). Bump
/// both when the functions below change.
const PLUGIN_VERSION: u32 = 1;

// Declaring the functions `crates/cli/web/net.js` provides. Those that take
// only numbers are safe: the JS answers "closed" or "none" for an id that
// isn't open. Those that take a pointer read or write the wasm memory there,
// so they are `unsafe`, each called only by the safe function below it.
#[allow(unsafe_code)]
unsafe extern "C" {
    /// Opens a socket to the URL of `url_len` bytes of UTF-8 at `url`:
    /// its id, or -1 where the browser refuses the URL.
    unsafe fn shuyi_net_open(url: *const u8, url_len: u32) -> i32;
    /// 0 connecting, 1 open, 2 closed (or closing, or no such socket).
    safe fn shuyi_net_state(id: i32) -> i32;
    /// Sends the `len` bytes of UTF-8 at `text` as one text message: 0 once
    /// the browser has it, -1 when the socket isn't open.
    unsafe fn shuyi_net_send(id: i32, text: *const u8, len: u32) -> i32;
    /// The next received message's length in bytes, or -1 when none waits.
    safe fn shuyi_net_next_len(id: i32) -> i32;
    /// Copies the next received message into the `capacity` bytes at
    /// `buffer` and drops it from the queue: its length, or -1 when none
    /// waits or it doesn't fit (then it stays).
    unsafe fn shuyi_net_take(id: i32, buffer: *mut u8, capacity: u32) -> i32;
    /// Closes the socket and forgets it.
    safe fn shuyi_net_close(id: i32);
    /// The length in bytes of the page's `location.hash`, as UTF-8.
    safe fn shuyi_net_hash_len() -> u32;
    /// Writes the page's `location.hash` into the `capacity` bytes at
    /// `buffer` if it fits: its length either way.
    unsafe fn shuyi_net_hash(buffer: *mut u8, capacity: u32) -> u32;
}

/// What the JS loader calls to check the plugin's version.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn shuyi_net_crate_version() -> u32 {
    PLUGIN_VERSION
}

/// A slice's length for the plugin: a wasm32 slice is never longer than
/// `u32::MAX` bytes.
fn length(bytes: &[u8]) -> u32 {
    u32::try_from(bytes.len()).unwrap_or(u32::MAX)
}

/// [`shuyi_net_open`] on `url`.
fn open(url: &[u8]) -> i32 {
    // SAFETY: the JS reads `url`'s bytes before it returns and keeps none.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_open(url.as_ptr(), length(url))
    }
}

/// [`shuyi_net_send`] of `text`.
fn send(id: i32, text: &[u8]) -> i32 {
    // SAFETY: the JS reads `text`'s bytes before it returns and keeps none.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_send(id, text.as_ptr(), length(text))
    }
}

/// [`shuyi_net_take`] into `buffer`.
fn take(id: i32, buffer: &mut [u8]) -> i32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start before
    // it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_take(id, buffer.as_mut_ptr(), length(buffer))
    }
}

/// [`shuyi_net_hash`] into `buffer`.
fn hash(buffer: &mut [u8]) -> u32 {
    // SAFETY: the JS writes at most `buffer.len()` bytes at its start before
    // it returns, and keeps no pointer.
    #[allow(unsafe_code)]
    unsafe {
        shuyi_net_hash(buffer.as_mut_ptr(), length(buffer))
    }
}

/// The page's `location.hash`, `#` and all; empty with none.
pub(crate) fn page_hash() -> String {
    let mut buffer = vec![0; shuyi_net_hash_len() as usize];
    // The hash can't change between the two calls: no script runs between.
    let written = hash(&mut buffer) as usize;
    buffer.truncate(written);
    String::from_utf8_lossy(&buffer).into_owned()
}

/// Where a [`WebSocket`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// Dialling: sends fail until it opens.
    Connecting,
    /// Open: messages go both ways.
    Open,
    /// Closed, by either end or by the network, or never opened: nothing
    /// more comes, but what came before it closed can still be read.
    Closed,
}

/// A WebSocket the page dialled out on, carrying text messages. Dropping
/// it closes it.
#[derive(Debug)]
pub(crate) struct WebSocket {
    id: i32,
}

impl WebSocket {
    /// Dials `url` (`ws://host:port/`): `None` when the browser refuses
    /// it at once. A refusal by the other end shows later, as
    /// [`State::Closed`].
    pub(crate) fn open(url: &str) -> Option<Self> {
        let id = open(url.as_bytes());
        (id >= 0).then_some(Self { id })
    }

    /// Where it is.
    pub(crate) fn state(&self) -> State {
        match shuyi_net_state(self.id) {
            0 => State::Connecting,
            1 => State::Open,
            _ => State::Closed,
        }
    }

    /// Sends `text` as one message: whether the browser took it (it
    /// doesn't while the socket isn't open).
    pub(crate) fn send(&self, text: &str) -> bool {
        send(self.id, text.as_bytes()) == 0
    }

    /// The next message received, oldest first, if one waits.
    pub(crate) fn recv(&self) -> Option<String> {
        let len = usize::try_from(shuyi_net_next_len(self.id)).ok()?;
        let mut buffer = vec![0; len];
        let taken = usize::try_from(take(self.id, &mut buffer)).ok()?;
        buffer.truncate(taken);
        Some(String::from_utf8_lossy(&buffer).into_owned())
    }

    /// Closes it.
    pub(crate) fn close(&self) {
        shuyi_net_close(self.id);
    }
}

impl Drop for WebSocket {
    fn drop(&mut self) {
        self.close();
    }
}
