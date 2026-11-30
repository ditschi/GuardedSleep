//! The stateful objects of the web client: a pairing session and a link, driven by JSON.

use wasm_bindgen::prelude::*;

use guardedsleep_core::link::{Link, LinkConfig, LinkInput};
use guardedsleep_core::session::{Input, Session, SessionConfig};

#[wasm_bindgen]
pub struct WasmSession {
    inner: Session,
}

#[wasm_bindgen]
impl WasmSession {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmSession, JsError> {
        let cfg: SessionConfig = serde_json::from_str(config_json)?;
        let inner = Session::new(cfg).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { inner })
    }

    /// Returns a JSON array of actions.
    pub fn handle(&mut self, now_ms: f64, input_json: &str) -> Result<String, JsError> {
        let input: Input = serde_json::from_str(input_json)?;
        let actions = self.inner.handle(now_ms.max(0.0) as u64, input);
        Ok(serde_json::to_string(&actions)?)
    }
}

/// ADR-017 link. `now_ms` must be monotonic (clamp `Date.now()` so it never goes backwards).
#[wasm_bindgen]
pub struct WasmLink {
    inner: Link,
}

#[wasm_bindgen]
impl WasmLink {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<WasmLink, JsError> {
        let cfg: LinkConfig = serde_json::from_str(config_json)?;
        let inner = Link::new(cfg).map_err(|e| JsError::new(&e.to_string()))?;
        Ok(Self { inner })
    }

    /// Returns a JSON array of `LinkAction`s.
    pub fn handle(&mut self, now_ms: f64, input_json: &str) -> Result<String, JsError> {
        let input: LinkInput = serde_json::from_str(input_json)?;
        let actions = self.inner.handle(now_ms.max(0.0) as u64, input);
        Ok(serde_json::to_string(&actions)?)
    }

    #[wasm_bindgen(js_name = roomId)]
    pub fn room_id(&self) -> String {
        self.inner.room_id().to_owned()
    }
}
