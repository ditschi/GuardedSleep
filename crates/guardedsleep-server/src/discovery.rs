//! mDNS discovery of the LAN listener (`add-offline-lan` task 3.6): a PC baby advertises its
//! listener while the LAN port is open, a PC parent browses for the phone's or the PC's.
//!
//! Everything that touches the network sits behind [`Discovery`], so tests inject a fake and no
//! test sends multicast. [`MdnsDiscovery`] is the one real implementation, on `mdns-sd`.
//!
//! What is advertised is deliberately little: the service type, a random instance name that is
//! made fresh for every opening of the LAN port, the one private default-route address and the
//! port. There is no TXT data and no host name of the machine. Nothing derives from the PSK, the
//! admission keys or their handles (AGENTS.md section 7.8). Nothing here logs.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use mdns_sd::{IfKind, ServiceDaemon, ServiceEvent, ServiceInfo};

/// The service type of a GuardedSleep LAN listener. Android task 2.1 (`add-offline-lan`) MUST
/// register and browse the same type (NSD spells it `_guardedsleep._tcp.` without the domain);
/// otherwise the phone and the PC never find each other.
pub const SERVICE_TYPE: &str = "_guardedsleep._tcp.local.";

/// Called for each address a browse resolves; may run on any thread and must not block.
pub type Found = Arc<dyn Fn(SocketAddr) + Send + Sync>;

/// Keeps a browse running; dropping it stops the browse.
pub type BrowseGuard = Box<dyn Send>;

/// The network side of discovery. Failures are returned and then ignored by the callers: the
/// stored address and port still work without discovery.
pub trait Discovery: Send + Sync + std::fmt::Debug {
    /// Announces one service named `token` on `listener` (its private address and LAN port).
    fn advertise(&self, token: &str, listener: SocketAddr) -> io::Result<()>;
    /// Withdraws the service `token` again.
    fn withdraw(&self, token: &str);
    /// Browses for [`SERVICE_TYPE`] on the interface that owns `via`, until the guard is dropped.
    fn browse(&self, via: IpAddr, found: Found) -> io::Result<BrowseGuard>;
}

/// A fresh instance name: 64 bits from the OS CSPRNG as hex, unrelated to every key. `None` when
/// the system has no randomness (then nothing is advertised).
pub(crate) fn session_token() -> Option<String> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().fold(String::with_capacity(16), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    }))
}

fn fullname(token: &str) -> String {
    format!("{token}.{SERVICE_TYPE}")
}

fn other(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

/// mDNS on `mdns-sd`. The daemon thread starts with the first use, so a local server without a
/// pairing opens no multicast socket.
#[derive(Default)]
pub struct MdnsDiscovery {
    daemon: Mutex<Option<ServiceDaemon>>,
}

impl std::fmt::Debug for MdnsDiscovery {
    // The daemon has no `Debug`, and a derived one would print nothing useful anyway.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MdnsDiscovery")
    }
}

impl MdnsDiscovery {
    pub fn new() -> Self {
        Self::default()
    }

    /// The daemon, limited to the interface that owns `via`: no mDNS on Docker, VPN or guest
    /// interfaces of the machine.
    fn daemon_on(&self, via: IpAddr) -> io::Result<ServiceDaemon> {
        let mut slot = self.daemon.lock().map_err(other)?;
        let daemon = match slot.as_ref() {
            Some(d) => d.clone(),
            None => {
                let d = ServiceDaemon::new().map_err(other)?;
                slot.replace(d.clone());
                d
            }
        };
        daemon.disable_interface(IfKind::All).map_err(other)?;
        daemon.enable_interface(IfKind::Addr(via)).map_err(other)?;
        Ok(daemon)
    }

    fn existing(&self) -> Option<ServiceDaemon> {
        self.daemon.lock().ok()?.clone()
    }
}

impl Drop for MdnsDiscovery {
    fn drop(&mut self) {
        if let Some(d) = self.existing() {
            let _ = d.shutdown();
        }
    }
}

/// Stops the browse of the daemon when dropped.
struct MdnsBrowse(ServiceDaemon);

impl Drop for MdnsBrowse {
    fn drop(&mut self) {
        let _ = self.0.stop_browse(SERVICE_TYPE);
    }
}

impl Discovery for MdnsDiscovery {
    fn advertise(&self, token: &str, listener: SocketAddr) -> io::Result<()> {
        let daemon = self.daemon_on(listener.ip())?;
        // The host name is the token too: the machine's own name would tell the guests more.
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            token,
            &format!("{token}.local."),
            listener.ip(),
            listener.port(),
            None::<HashMap<String, String>>,
        )
        .map_err(other)?;
        daemon.register(info).map_err(other)
    }

    fn withdraw(&self, token: &str) {
        if let Some(daemon) = self.existing() {
            let _ = daemon.unregister(&fullname(token));
        }
    }

    fn browse(&self, via: IpAddr, found: Found) -> io::Result<BrowseGuard> {
        let daemon = self.daemon_on(via)?;
        let events = daemon.browse(SERVICE_TYPE).map_err(other)?;
        // Ends with the browse: `stop_browse` sends `SearchStopped`, a shutdown closes the channel.
        std::thread::spawn(move || {
            while let Ok(event) = events.recv() {
                match event {
                    ServiceEvent::ServiceResolved(service) => {
                        for ip in service.get_addresses() {
                            found(SocketAddr::new(ip.to_ip_addr(), service.get_port()));
                        }
                    }
                    ServiceEvent::SearchStopped(_) => break,
                    _ => {}
                }
            }
        });
        Ok(Box::new(MdnsBrowse(daemon)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_16_hex_characters_and_differ() {
        let a = session_token().unwrap();
        let b = session_token().unwrap();
        assert_eq!(a.len(), 16);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn the_service_type_is_the_one_the_phone_registers() {
        assert_eq!(SERVICE_TYPE, "_guardedsleep._tcp.local.");
        assert_eq!(fullname("ab"), "ab._guardedsleep._tcp.local.");
    }
}
