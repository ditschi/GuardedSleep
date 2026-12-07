//! What the PC parent's page may learn from discovery (`GET /lan/candidates`, task 3.6).
//!
//! Anyone on the Wi-Fi can advertise `_guardedsleep._tcp`, so a candidate is only a lead: the
//! core proves the listener by the peer's sealed message before it stores an address. Here the
//! page is merely shielded from floods: one browse is shared by at most [`MAX_STREAMS`] open
//! streams and stops with the last one, and each stream passes only private addresses, never its own listener, each
//! address once, at most [`MAX_DISTINCT`] of them and [`MAX_PER_WINDOW`] per [`WINDOW`].

use std::collections::HashSet;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;

use crate::discovery::{BrowseGuard, Discovery};
use crate::lan_address;

/// Streams open at once: a page needs one, a second tab or a reconnect a few more.
pub(crate) const MAX_STREAMS: usize = 4;
/// Distinct addresses one stream may report.
const MAX_DISTINCT: usize = 8;
/// Events one stream may send per [`WINDOW`]. An address held back is not remembered, so it can
/// pass when it is announced again.
const MAX_PER_WINDOW: u32 = 5;
const WINDOW: Duration = Duration::from_secs(60);
/// Raw candidates buffered between the browse thread and the streams; a slow stream skips ahead.
const RAW_BACKLOG: usize = 64;

/// The per-stream rules, without any I/O.
#[derive(Debug)]
pub(crate) struct Filter {
    own: Option<SocketAddr>,
    seen: HashSet<SocketAddr>,
    window: Option<(Instant, u32)>,
}

impl Filter {
    /// `own`: the listener this machine advertises, which is never a candidate.
    pub(crate) fn new(own: Option<SocketAddr>) -> Self {
        Self {
            own,
            seen: HashSet::new(),
            window: None,
        }
    }

    /// A private address that is not ours, not reported yet and within the distinct cap.
    fn worth_reporting(&self, addr: SocketAddr) -> bool {
        let private = lan_address::accept(addr.ip()).is_some();
        let foreign = Some(addr) != self.own;
        let fresh = !self.seen.contains(&addr);
        private && foreign && fresh && self.seen.len() < MAX_DISTINCT
    }

    /// Whether `addr` goes to the page now.
    pub(crate) fn admit(&mut self, addr: SocketAddr, now: Instant) -> bool {
        let addr = SocketAddr::new(addr.ip().to_canonical(), addr.port());
        if !self.worth_reporting(addr) {
            return false;
        }
        let (start, count) = match self.window {
            Some((start, count)) if now.duration_since(start) < WINDOW => (start, count),
            _ => (now, 0),
        };
        if count >= MAX_PER_WINDOW {
            self.window = Some((start, count));
            return false;
        }
        self.window = Some((start, count + 1));
        self.seen.insert(addr);
        true
    }
}

#[derive(Default)]
struct Active {
    streams: usize,
    browse: Option<BrowseGuard>,
}

/// Why a stream could not join the browse.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SubscribeError {
    /// [`MAX_STREAMS`] streams are open already.
    Busy,
    /// The network side would not start a browse.
    Unavailable,
}

/// The one browse of the server, shared by the open streams.
pub(crate) struct Browser {
    discovery: Arc<dyn Discovery>,
    raw: broadcast::Sender<SocketAddr>,
    active: Mutex<Active>,
}

/// One stream's share of the browse: raw candidates, and the browse stops with the last one.
pub(crate) struct Subscription {
    pub(crate) raw: broadcast::Receiver<SocketAddr>,
    owner: Arc<Browser>,
}

impl Browser {
    pub(crate) fn new(discovery: Arc<dyn Discovery>) -> Arc<Self> {
        Arc::new(Self {
            discovery,
            raw: broadcast::channel(RAW_BACKLOG).0,
            active: Mutex::new(Active::default()),
        })
    }

    /// Joins the browse on the interface of `via`, starting it for the first stream. Starting a
    /// browse talks to the mDNS daemon and may block, so async callers run this off the workers.
    pub(crate) fn subscribe(
        self: &Arc<Self>,
        via: std::net::IpAddr,
    ) -> Result<Subscription, SubscribeError> {
        let mut active = self
            .active
            .lock()
            .map_err(|_| SubscribeError::Unavailable)?;
        if active.streams >= MAX_STREAMS {
            return Err(SubscribeError::Busy);
        }
        if active.browse.is_none() {
            let raw = self.raw.clone();
            let found = Arc::new(move |addr| {
                // No receiver is fine: the stream that wanted it just left.
                let _ = raw.send(addr);
            });
            active.browse = Some(
                self.discovery
                    .browse(via, found)
                    .map_err(|_| SubscribeError::Unavailable)?,
            );
        }
        active.streams += 1;
        Ok(Subscription {
            raw: self.raw.subscribe(),
            owner: self.clone(),
        })
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Ok(mut active) = self.owner.active.lock() {
            active.streams = active.streams.saturating_sub(1);
            if active.streams == 0 {
                active.browse = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addr(s: &str) -> SocketAddr {
        s.parse().unwrap()
    }

    fn filter() -> Filter {
        Filter::new(Some(addr("192.168.1.20:8787")))
    }

    // spec: offline-lan/fake-responder-floods-discovery
    #[test]
    fn a_private_address_is_reported_once() {
        let (mut f, now) = (filter(), Instant::now());
        assert!(f.admit(addr("192.168.1.9:8787"), now));
        assert!(!f.admit(addr("192.168.1.9:8787"), now));
        assert!(f.admit(addr("[fd12::5]:8787"), now));
    }

    #[test]
    fn the_fifth_stream_is_busy_and_a_dropped_one_frees_its_place() {
        #[derive(Debug)]
        struct Quiet;
        impl Discovery for Quiet {
            fn advertise(&self, _: &str, _: SocketAddr) -> std::io::Result<()> {
                Ok(())
            }
            fn withdraw(&self, _: &str) {}
            fn browse(
                &self,
                _: std::net::IpAddr,
                _: crate::discovery::Found,
            ) -> std::io::Result<BrowseGuard> {
                Ok(Box::new(()))
            }
        }
        let browser = Browser::new(Arc::new(Quiet));
        let via = "192.168.1.20".parse().unwrap();
        let mut held: Vec<_> = (0..MAX_STREAMS)
            .map(|_| browser.subscribe(via).unwrap())
            .collect();
        assert_eq!(browser.subscribe(via).err(), Some(SubscribeError::Busy));
        held.pop();
        assert!(browser.subscribe(via).is_ok());
    }

    #[test]
    fn public_loopback_link_local_and_own_addresses_are_dropped() {
        let (mut f, now) = (filter(), Instant::now());
        for bad in [
            "8.8.8.8:8787",
            "127.0.0.1:8787",
            "169.254.1.1:8787",
            "100.64.0.5:8787",
            "[fe80::1]:8787",
            "[::ffff:8.8.8.8]:8787",
            "192.168.1.20:8787",
        ] {
            assert!(!f.admit(addr(bad), now), "{bad}");
        }
        // The same machine on another port is another service.
        assert!(f.admit(addr("192.168.1.20:9000"), now));
    }

    // spec: offline-lan/fake-responder-floods-discovery
    #[test]
    fn a_stream_reports_at_most_eight_distinct_addresses() {
        let (mut f, mut now) = (filter(), Instant::now());
        let mut sent = 0;
        for i in 0..30u32 {
            // Time passes, so only the distinct cap holds.
            now += WINDOW;
            sent += u32::from(f.admit(addr(&format!("10.0.0.{}:8787", i + 1)), now));
        }
        assert_eq!(sent, 8);
    }

    // spec: offline-lan/fake-responder-floods-discovery
    #[test]
    fn the_rate_cap_holds_and_the_window_reopens() {
        let (mut f, now) = (filter(), Instant::now());
        let passed = (1..=8)
            .filter(|i| f.admit(addr(&format!("10.0.0.{i}:8787")), now))
            .count();
        assert_eq!(passed as u32, MAX_PER_WINDOW);
        // Held back, not remembered: it passes in the next window.
        let later = now + WINDOW;
        assert!(f.admit(addr("10.0.0.8:8787"), later));
    }
}
