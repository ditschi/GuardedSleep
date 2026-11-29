//! The Host/Origin guard of the loopback listener (ADR-021 section 1).

use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;

use super::AppState;
use super::response::text;

/// The loopback listener, known by its port.
#[derive(Debug, Clone, Copy)]
struct Loopback {
    port: u16,
}

impl Loopback {
    /// A loopback name with the listener's port.
    fn host_allowed(self, host: &str) -> bool {
        let port = self.port;
        let host = host.to_ascii_lowercase();
        [
            format!("localhost:{port}"),
            format!("127.0.0.1:{port}"),
            format!("[::1]:{port}"),
        ]
        .contains(&host)
    }

    /// Whether the request's `Host` header names this listener.
    fn host_header_ok(self, req: &Request) -> bool {
        req.headers()
            .get(header::HOST)
            .and_then(|h| h.to_str().ok())
            .is_some_and(|h| self.host_allowed(h))
    }

    /// Whether a present `Origin` is a page served from this listener.
    fn origin_header_ok(self, req: &Request) -> bool {
        match req.headers().get(header::ORIGIN) {
            None => true,
            Some(o) => o
                .to_str()
                .ok()
                .and_then(|o| o.strip_prefix("http://"))
                .is_some_and(|h| self.host_allowed(h)),
        }
    }
}

/// DNS-rebinding and cross-site protection of the loopback listener: the `Host` must be a
/// loopback name with the listener's port, and a present `Origin` must be a page served from such
/// a host.
pub(super) async fn guard(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let Some(port) = st.loopback_port else {
        return next.run(req).await;
    };
    let listener = Loopback { port };
    if !listener.host_header_ok(&req) || !listener.origin_header_ok(&req) {
        return text(StatusCode::FORBIDDEN, "forbidden\n");
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTENER: Loopback = Loopback { port: 8080 };

    #[test]
    fn loopback_hosts_need_the_listener_port() {
        assert!(LISTENER.host_allowed("localhost:8080"));
        assert!(LISTENER.host_allowed("LOCALHOST:8080"));
        assert!(LISTENER.host_allowed("127.0.0.1:8080"));
        assert!(LISTENER.host_allowed("[::1]:8080"));
        assert!(!LISTENER.host_allowed("localhost:9999"));
        assert!(!LISTENER.host_allowed("localhost"));
        assert!(!LISTENER.host_allowed("evil.example:8080"));
        assert!(!LISTENER.host_allowed("192.168.1.5:8080"));
        assert!(!LISTENER.host_allowed("localhost.evil.example:8080"));
    }
}
