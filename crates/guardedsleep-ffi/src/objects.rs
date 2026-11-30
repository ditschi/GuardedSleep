//! The two objects platforms hold: a session and a link, each behind a mutex.

use std::sync::{Arc, Mutex};

use guardedsleep_core::link::{Link, LinkAction, LinkConfig, LinkInput};
use guardedsleep_core::session::{Action, Input, Session, SessionConfig};

use crate::error::CoreError;

#[derive(uniffi::Object)]
pub struct CoreSession {
    inner: Mutex<Session>,
}

#[uniffi::export]
impl CoreSession {
    #[uniffi::constructor]
    pub fn new(config: SessionConfig) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Mutex::new(Session::new(config)?),
        }))
    }

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep.
    pub fn handle(&self, now_ms: u64, input: Input) -> Vec<Action> {
        match self.inner.lock() {
            Ok(mut s) => s.handle(now_ms, input),
            Err(_) => Vec::new(),
        }
    }
}

/// One monitoring relationship (ADR-017). Platforms talk only to this object.
#[derive(uniffi::Object)]
pub struct CoreLink {
    inner: Mutex<Link>,
}

#[uniffi::export]
impl CoreLink {
    #[uniffi::constructor]
    pub fn new(config: LinkConfig) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Mutex::new(Link::new(config)?),
        }))
    }

    /// `now_ms` is a monotonic millisecond clock that keeps running in deep sleep; call with
    /// `Tick` at least every 500 ms while monitoring.
    pub fn handle(&self, now_ms: u64, input: LinkInput) -> Vec<LinkAction> {
        match self.inner.lock() {
            Ok(mut l) => l.handle(now_ms, input),
            Err(_) => Vec::new(),
        }
    }

    /// The PSK-derived signaling room id.
    pub fn room_id(&self) -> String {
        match self.inner.lock() {
            Ok(l) => l.room_id().to_owned(),
            Err(_) => String::new(),
        }
    }
}
