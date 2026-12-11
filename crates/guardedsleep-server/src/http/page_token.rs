//! The per-run page token of the loopback listener (`add-offline-lan`, "Page token", owner
//! decision 2026-12-07).
//!
//! The Host/Origin guard stops web pages and DNS rebinding but accepts a request without `Origin`,
//! so any local process could fill the key table, delete a live key or hold the LAN port open.
//! The token ties the API to the browser that was served the UI: the server draws 256 random bits
//! at every start, hands them out once, as a `SameSite=Strict; HttpOnly` cookie on the first
//! navigation to the UI, and `/admission`, `/lan`, `/lan/candidates` and `/lan-bridge` answer 403
//! without it. The cookie rides on the page's own same-origin requests (fetch, EventSource,
//! WebSocket); nothing in the page's code handles it. The token is never logged and never put in
//! a URL. The LAN port is not affected (it has its own admission).
//!
//! Limit: the cookie goes to whoever sends the first HTML GET, not provably to the browser the
//! binary opened. A hostile local process that wins that race holds the token and the real browser
//! then gets none: the UI is denied (denial of service), but the process learns nothing from the
//! server beyond what it could already reach, and it cannot read the browser's keys.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ctutils::CtEq;

use super::AppState;
use super::response::text;

const COOKIE_NAME: &str = "gs_page";

/// The token, and whether the one cookie has been handed out.
pub struct PageToken {
    value: String,
    issued: AtomicBool,
}

impl fmt::Debug for PageToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageToken(..)")
    }
}

impl PageToken {
    /// A fresh token from the operating system's generator, or none when it fails (the caller
    /// then does not start local mode: a loopback API without its token would be open).
    pub fn generate() -> Option<Self> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).ok()?;
        Some(Self::fixed(&URL_SAFE_NO_PAD.encode(bytes)))
    }

    /// A given token (the test seam of `Config::with_page_token`).
    pub fn fixed(value: &str) -> Self {
        Self {
            value: value.to_owned(),
            issued: AtomicBool::new(false),
        }
    }

    /// Whether the request carries the token, compared in constant time.
    fn presented(&self, headers: &HeaderMap) -> bool {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .filter(|(name, _)| *name == COOKIE_NAME)
            .any(|(_, v)| v.as_bytes().ct_eq(self.value.as_bytes()).to_bool())
    }

    /// Whether this call is the first and only handing out.
    fn claim(&self) -> bool {
        !self.issued.swap(true, Ordering::AcqRel)
    }

    /// Puts the cookie on `res` if this is the one handing out. The page is one per start, so it
    /// must not come from a shared cache.
    fn hand_out(&self, res: &mut Response) {
        if let Some(cookie) = self.claim().then(|| self.set_cookie()).flatten() {
            res.headers_mut().append(header::SET_COOKIE, cookie);
            res.headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        }
    }

    fn set_cookie(&self) -> Option<HeaderValue> {
        // No `Secure`: the page is plain http on loopback. No `Max-Age`: a session cookie ends with
        // the browser, like the page's own memory-only keys.
        HeaderValue::from_str(&format!(
            "{COOKIE_NAME}={}; SameSite=Strict; HttpOnly; Path=/",
            self.value
        ))
        .ok()
    }
}

/// The paths of the loopback API: everything that is not the UI itself.
fn is_api(path: &str) -> bool {
    path == "/lan"
        || path == "/lan-bridge"
        || path.starts_with("/lan/")
        || path == "/admission"
        || path.starts_with("/admission/")
}

/// A browser navigation to the UI: a plain `GET` that asks for HTML and is not an upgrade.
fn is_navigation(req: &Request) -> bool {
    req.method() == Method::GET
        && !req.headers().contains_key(header::UPGRADE)
        && req
            .headers()
            .get(header::ACCEPT)
            .and_then(|a| a.to_str().ok())
            .is_some_and(|a| a.contains("text/html"))
}

/// Refuses the API without the token and hands the token to the first UI navigation.
pub(super) async fn guard(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let Some(token) = st.page_token.clone() else {
        return next.run(req).await;
    };
    if is_api(req.uri().path()) {
        if !token.presented(req.headers()) {
            return text(StatusCode::FORBIDDEN, "forbidden\n");
        }
        return next.run(req).await;
    }
    let eligible = is_navigation(&req) && !token.presented(req.headers());
    let mut res = next.run(req).await;
    if eligible && res.status().is_success() {
        token.hand_out(&mut res);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(cookie: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_str(cookie).unwrap());
        h
    }

    #[test]
    fn only_the_exact_token_in_the_named_cookie_is_presented() {
        let t = PageToken::fixed("abc");
        assert!(t.presented(&headers("gs_page=abc")));
        assert!(t.presented(&headers("other=1; gs_page=abc; more=2")));
        assert!(!t.presented(&headers("gs_page=abx")));
        assert!(!t.presented(&headers("gs_page=abcd")));
        assert!(!t.presented(&headers("gs_page=ab")));
        assert!(!t.presented(&headers("gs_page=")));
        assert!(!t.presented(&headers("x_gs_page=abc")));
        assert!(!t.presented(&HeaderMap::new()));
    }

    #[test]
    fn the_token_is_handed_out_once_and_never_printed() {
        let t = PageToken::fixed("secret-value");
        assert!(t.claim());
        assert!(!t.claim());
        assert!(!format!("{t:?}").contains("secret-value"));
    }

    #[test]
    fn a_generated_token_is_long_and_never_repeats() {
        let a = PageToken::generate().unwrap();
        let b = PageToken::generate().unwrap();
        assert_eq!(a.value.len(), 43, "256 bits, base64url");
        assert_ne!(a.value, b.value);
    }

    #[test]
    fn the_cookie_is_strict_http_only_and_site_wide() {
        let c = PageToken::fixed("t").set_cookie().unwrap();
        assert_eq!(c, "gs_page=t; SameSite=Strict; HttpOnly; Path=/");
    }

    #[test]
    fn the_api_paths_are_exactly_the_loopback_api() {
        for p in [
            "/lan",
            "/lan/candidates",
            "/lan-bridge",
            "/admission/AAAA",
            "/admission",
        ] {
            assert!(is_api(p), "{p}");
        }
        for p in ["/", "/index.html", "/lanx", "/assets/lan.js", "/healthz"] {
            assert!(!is_api(p), "{p}");
        }
    }
}
