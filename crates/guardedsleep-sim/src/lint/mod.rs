//! `gs-sim lint-trace`: the shareable-artefact lint of test-schemas section 1.4. It rejects what a
//! trace must never contain (IP literals, real-looking fingerprints, ICE candidates and
//! credentials, URLs, absolute timestamps, key-like strings) and unknown fields.

use guardedsleep_core::pairing::decode_psk;
use serde_json::Value;

use crate::trace::TRACE_SCHEMA;
use crate::world::{SYNTH_PSK_PREFIX, SYNTH_SEED_PREFIX};

mod literals;
mod mask;
mod strings;

use literals::TraceString;

const TOP_LEVEL: &[&str] = &[
    "schema", "id", "class", "privacy", "origin", "seed", "config", "steps", "expect", "final",
];
/// Anything at or above this is more likely an epoch timestamp than a simulated duration.
const ABSOLUTE_MS: f64 = 1.0e11;

/// What one lint run collects: the declared PSK of the trace (the only key-like string it may
/// hold) and the problems found.
struct Lint<'a> {
    psk: &'a str,
    errs: Vec<String>,
}

impl Lint<'_> {
    fn error(&mut self, problem: impl Into<String>) {
        self.errs.push(problem.into());
    }

    fn header(&mut self, doc: &Value, obj: &serde_json::Map<String, Value>) {
        for k in obj.keys().filter(|k| !TOP_LEVEL.contains(&k.as_str())) {
            self.error(format!("unknown top-level field `{k}`"));
        }
        if doc["schema"] != TRACE_SCHEMA {
            self.error(format!("schema must be {TRACE_SCHEMA}"));
        }
        if doc["privacy"] != "shareable" {
            self.error("privacy must be `shareable`");
        }
        if !matches!(doc["class"].as_str(), Some("golden" | "simulated")) {
            self.error("class must be golden or simulated for a committed trace");
        }
    }

    /// The PSK and the seed must be the declared synthetic ones.
    fn secrets(&mut self, doc: &Value) {
        let psk_bytes = decode_psk(self.psk).unwrap_or_default();
        if !psk_bytes.starts_with(SYNTH_PSK_PREFIX) {
            self.error("config.psk_b64url is not a declared synthetic PSK");
        }
        // The seed predicts every nonce and secret of a run: a real one must never be committed.
        let seed_hex: String = SYNTH_SEED_PREFIX
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let synthetic = doc["config"]["seed"]
            .as_str()
            .is_some_and(|s| s.starts_with(&seed_hex));
        if !synthetic {
            self.error("config.seed is not a declared synthetic seed");
        }
    }

    /// Steps and expectations pair up, are numbered in order and never run backwards in time.
    fn steps(&mut self, doc: &Value) {
        let (Some(steps), Some(expect)) = (doc["steps"].as_array(), doc["expect"].as_array())
        else {
            self.error("steps/expect missing");
            return;
        };
        if steps.len() != expect.len() {
            self.error("steps and expect differ in length");
        }
        let mut last = 0u64;
        for (i, s) in steps.iter().enumerate() {
            if s["n"].as_u64() != Some(i as u64) {
                self.error(format!("step {i}: `n` is not the step index"));
            }
            let now = s["now"].as_u64().unwrap_or(0);
            if now < last {
                self.error(format!("step {i}: `now` runs backwards"));
            }
            last = now;
        }
    }

    /// Every string and number of the document.
    fn walk(&mut self, v: &Value) {
        match v {
            Value::String(s) if s != self.psk => self.string(&TraceString(s)),
            Value::Number(n) if n.as_f64().is_some_and(|f| f.abs() >= ABSOLUTE_MS) => {
                self.error(format!("number {n} looks like an absolute timestamp"));
            }
            Value::Array(a) => a.iter().for_each(|x| self.walk(x)),
            Value::Object(o) => o.values().for_each(|x| self.walk(x)),
            _ => {}
        }
    }
}

pub fn lint_trace(text: &str) -> Vec<String> {
    let doc: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return vec![format!("not JSON: {e}")],
    };
    let Some(obj) = doc.as_object() else {
        return vec!["top level is not an object".into()];
    };
    let mut lint = Lint {
        psk: doc["config"]["psk_b64url"].as_str().unwrap_or(""),
        errs: Vec::new(),
    };
    lint.header(&doc, obj);
    lint.secrets(&doc);
    lint.steps(&doc);
    lint.walk(&doc);
    let mut errs = lint.errs;
    errs.sort();
    errs.dedup();
    errs
}

#[cfg(test)]
mod tests;
