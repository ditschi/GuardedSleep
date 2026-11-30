//! Evaluates one conformance case (JSON in, JSON out). Every binding (Rust, Kotlin via UniFFI,
//! WASM) runs `vectors/conformance.json` through this entry point and compares against `expect`,
//! so all platforms provably share one behaviour.
//!
//! A case names its `kind`; each family of kinds lives in its own module as a table from the
//! kind to the function that evaluates it.

use serde_json::{Value, json};

mod admission;
mod case;
// Envelope vector evaluation needs fixed-nonce sealing: never part of a release build.
#[cfg(any(test, feature = "conformance"))]
mod envelope;
mod hex;
mod invite;
mod parsing;
mod proofs;
mod replay;

#[cfg(test)]
mod tests;

use case::Case;

/// Evaluates the case of one kind.
type Handler = fn(&Case) -> Result<Value, String>;

/// The tables of all families.
const KINDS: &[&[(&str, Handler)]] = &[
    parsing::KINDS,
    admission::KINDS,
    proofs::KINDS,
    invite::KINDS,
    #[cfg(any(test, feature = "conformance"))]
    envelope::KINDS,
    replay::KINDS,
];

pub fn evaluate(case_json: &str) -> String {
    match evaluate_value(case_json) {
        Ok(v) => v.to_string(),
        Err(e) => json!({ "error": e }).to_string(),
    }
}

fn evaluate_value(case_json: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(case_json).map_err(|e| e.to_string())?;
    if let Some(schema) = value.get("schema") {
        return replay::eval_trace(&value, schema);
    }
    let case = Case(&value);
    let kind = case.str("kind")?;
    let handler = KINDS
        .iter()
        .flat_map(|table| table.iter())
        .find(|(name, _)| *name == kind)
        .map(|(_, handler)| handler);
    match handler {
        Some(handler) => handler(&case),
        None => Err(format!("unknown kind {kind}")),
    }
}
