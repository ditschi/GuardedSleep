//! Recording of `gs-trace/1` documents: for each `Link` instance the exact `(now, input)` steps
//! and the actions it returned.

use guardedsleep_core::link::{LinkAction, LinkConfig, LinkInput, LinkState};
use serde_json::{Value, json};

use crate::rng::Seed;

pub const TRACE_SCHEMA: &str = "gs-trace/1";

/// One input the `Link` was given and the virtual time it got it at.
pub struct RecordedStep {
    pub now: u64,
    pub input: LinkInput,
}

/// Which `Link` instance of which actor a recording belongs to.
pub struct RecId<'a> {
    pub actor: &'a str,
    pub instance: u32,
}

pub struct TraceRec {
    pub actor: String,
    pub instance: u32,
    pub config: LinkConfig,
    pub steps: Vec<RecordedStep>,
    pub expect: Vec<Vec<LinkAction>>,
    pub final_state: Option<LinkState>,
}

/// What identifies a recorded document: its id, the seed of the run and the scenario that made it.
pub struct TraceOrigin<'a> {
    pub id: &'a str,
    pub seed: Seed,
    pub scenario: &'a str,
}

impl TraceRec {
    pub fn new(id: RecId, config: LinkConfig) -> Self {
        Self {
            actor: id.actor.to_owned(),
            instance: id.instance,
            config,
            steps: Vec::new(),
            expect: Vec::new(),
            final_state: None,
        }
    }

    pub fn push(&mut self, step: RecordedStep, actions: &[LinkAction]) {
        self.steps.push(step);
        self.expect.push(actions.to_vec());
    }

    /// One top-level field per line, one step and one expectation per line, so diffs stay readable.
    pub fn to_json(&self, origin: &TraceOrigin) -> String {
        let steps = self.steps.iter().enumerate().map(|(n, step)| {
            json!({"n": n, "now": step.now, "input": input_json(&step.input)}).to_string()
        });
        let expect = self
            .expect
            .iter()
            .map(|a| serde_json::to_string(a).unwrap_or_default());
        let provenance = json!({
            "core_version": env!("CARGO_PKG_VERSION"),
            "harness": "sim/1",
            "scenario": origin.scenario,
        });
        let mut out = String::from("{\n");
        out.push_str(&format!("  \"schema\": \"{TRACE_SCHEMA}\",\n"));
        out.push_str(&format!("  \"id\": {},\n", Value::from(origin.id)));
        out.push_str("  \"class\": \"simulated\",\n");
        out.push_str("  \"privacy\": \"shareable\",\n");
        out.push_str(&format!("  \"origin\": {provenance},\n"));
        out.push_str(&format!("  \"seed\": {},\n", origin.seed));
        out.push_str(&format!(
            "  \"config\": {},\n",
            serde_json::to_string(&self.config).unwrap_or_default()
        ));
        out.push_str("  \"steps\": [\n");
        out.push_str(&indent_lines(steps));
        out.push_str("\n  ],\n  \"expect\": [\n");
        out.push_str(&indent_lines(expect));
        out.push_str("\n  ]");
        if let Some(state) = self.final_state {
            out.push_str(&format!(",\n  \"final\": {}", json!({ "state": state })));
        }
        out.push_str("\n}\n");
        out
    }
}

/// The input as recorded. The raw ambient frame levels of a room measurement are never written
/// into a trace (`adapt-alert-volume-to-surroundings`, "The measurer holds nothing"): only the kind
/// and the frame count are, so a shared trace carries no sound level of the room.
fn input_json(input: &LinkInput) -> Value {
    match input {
        LinkInput::AmbientFrames { values } => json!({"AmbientFrames": {"frames": values.len()}}),
        other => json!(other),
    }
}

fn indent_lines(lines: impl Iterator<Item = String>) -> String {
    lines
        .map(|l| format!("    {l}"))
        .collect::<Vec<_>>()
        .join(",\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // spec: parent-alerts/the-measurer-holds-nothing
    fn a_recorded_ambient_input_keeps_the_kind_and_the_count_but_no_level() {
        let step = RecordedStep {
            now: 5,
            input: LinkInput::AmbientFrames {
                values: vec![0.083711, 0.084123, 0.5],
            },
        };
        let json = input_json(&step.input).to_string();
        assert_eq!(json, r#"{"AmbientFrames":{"frames":3}}"#);
        assert!(!json.contains("0.0837") && !json.contains("0.5"));
    }

    #[test]
    fn other_inputs_are_recorded_as_before() {
        assert_eq!(
            input_json(&LinkInput::AmbientUnavailable),
            json!(LinkInput::AmbientUnavailable)
        );
    }
}
