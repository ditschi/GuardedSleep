//! Plain-text responses and the security headers every response carries.

use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

const SECURITY_HEADERS: [(HeaderName, &str); 4] = [
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::X_FRAME_OPTIONS, "DENY"),
    (header::REFERRER_POLICY, "no-referrer"),
    // The web parent measures the room once per alert (`web-client`); no other origin or frame may
    // ask for the microphone. https://developer.mozilla.org/docs/Web/HTTP/Headers/Permissions-Policy
    (
        HeaderName::from_static("permissions-policy"),
        "microphone=(self), geolocation=()",
    ),
];

pub(super) fn with_security_headers(mut res: Response) -> Response {
    for (name, value) in SECURITY_HEADERS {
        res.headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    res
}

pub(super) fn text(status: StatusCode, body: &'static str) -> Response {
    let res = (
        status,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response();
    with_security_headers(res)
}
