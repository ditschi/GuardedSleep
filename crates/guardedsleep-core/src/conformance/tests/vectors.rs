//! The shared vector file through the evaluator.

use serde_json::Value;

use crate::conformance::evaluate;

#[test]
fn all_vectors_match() {
    let raw = include_str!("../../../vectors/conformance.json");
    let cases: Vec<Value> = serde_json::from_str(raw).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?").to_owned();
        let got: Value = serde_json::from_str(&evaluate(&case.to_string())).unwrap();
        assert_eq!(got, case["expect"], "vector `{name}`");
    }
}

#[test]
fn unknown_trace_schema_is_rejected() {
    let got: Value = serde_json::from_str(&evaluate(
        r#"{"schema":"gs-trace/2","config":{},"steps":[]}"#,
    ))
    .unwrap();
    assert!(got["error"].is_string());
}

#[test]
fn a_case_without_a_known_kind_is_an_error() {
    for raw in [r#"{}"#, r#"{"kind":"nope"}"#, "not json"] {
        let got: Value = serde_json::from_str(&evaluate(raw)).unwrap();
        assert!(got["error"].is_string(), "{raw}");
    }
}
