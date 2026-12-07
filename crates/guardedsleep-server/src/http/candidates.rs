//! `GET /lan/candidates`: the LAN listeners that mDNS found, as Server-Sent Events (loopback only,
//! `add-offline-lan` task 3.6).
//!
//! Each event is `data: {"host":"<ip>","port":<n>}` and the page feeds it to the core as a
//! candidate. A candidate is only a lead (the peer proves the listener later), so the stream
//! carries nothing but private addresses, each once, within the caps of `candidates::Filter`.
//! The browse runs while a stream is open. No address or name is logged here.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::Instant;

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures_util::stream::{self, Stream};
use tokio::sync::{broadcast, watch};

use super::AppState;
use super::response::{text, with_security_headers};
use crate::candidates::{Filter, SubscribeError, Subscription};

/// What one stream carries between events.
struct Feed {
    sub: Subscription,
    filter: Filter,
    shutdown: watch::Receiver<bool>,
}

impl Feed {
    /// The next candidate for the page, or none when the server stops.
    async fn next(&mut self) -> Option<SocketAddr> {
        loop {
            tokio::select! {
                got = self.sub.raw.recv() => match got {
                    Ok(addr) if self.filter.admit(addr, Instant::now()) => return Some(addr),
                    // A slow page missed some raw candidates; the rest still count.
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return None,
                },
                _ = self.shutdown.changed() => return None,
            }
        }
    }
}

fn events(feed: Feed) -> impl Stream<Item = Result<Event, Infallible>> {
    stream::unfold(feed, |mut feed| async move {
        let addr = feed.next().await?;
        let data = serde_json::json!({ "host": addr.ip().to_string(), "port": addr.port() });
        Some((Ok(Event::default().data(data.to_string())), feed))
    })
}

pub(super) async fn candidates(State(st): State<AppState>) -> Response {
    let (Some(browser), Some(lan)) = (&st.candidates, &st.lan) else {
        return text(StatusCode::NOT_FOUND, "no discovery\n");
    };
    let Some((host, port)) = lan.report().await else {
        return text(StatusCode::NOT_FOUND, "no LAN address\n");
    };
    let Ok(via) = host.parse() else {
        return text(StatusCode::NOT_FOUND, "no LAN address\n");
    };
    // Starting the browse talks to the mDNS daemon and may block: off the async workers.
    let joining = browser.clone();
    let sub = match tokio::task::spawn_blocking(move || joining.subscribe(via)).await {
        Ok(Ok(sub)) => sub,
        Ok(Err(SubscribeError::Busy)) => {
            return text(StatusCode::SERVICE_UNAVAILABLE, "too many streams\n");
        }
        _ => {
            return text(
                StatusCode::SERVICE_UNAVAILABLE,
                "discovery is not available\n",
            );
        }
    };
    let feed = Feed {
        sub,
        filter: Filter::new(Some(SocketAddr::new(via, port))),
        shutdown: st.shutdown.clone(),
    };
    let sse = Sse::new(events(feed)).keep_alive(KeepAlive::default());
    let mut res = sse.into_response();
    // The addresses of this network: never cached.
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    with_security_headers(res)
}
