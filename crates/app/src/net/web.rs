//! The web's client: none yet. [`Client::connect`] is
//! [`ConnectError::Unsupported`] until the browser's WebSocket
//! takes its place behind the same API, so no `Client` is ever made here.

use super::{ConnectError, WsError, WsEvent, WsOptions};

#[derive(Debug)]
pub(super) enum Client {}

impl Client {
    pub(super) fn connect(_url: &str, _options: WsOptions) -> Result<Self, ConnectError> {
        Err(ConnectError::Unsupported)
    }

    pub(super) fn send(&mut self, _bytes: &[u8]) -> Result<(), WsError> {
        match *self {}
    }

    pub(super) fn poll(&mut self) -> Vec<WsEvent> {
        match *self {}
    }

    pub(super) fn close(&mut self) {
        match *self {}
    }
}
