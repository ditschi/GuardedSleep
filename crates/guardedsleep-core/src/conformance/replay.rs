//! Cases that replay a trace of steps through a `Session` or a `Link`.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use crate::link::{Link, LinkConfig, LinkInput};
use crate::session::{Input, Session, SessionConfig};

pub(super) const KINDS: &[(&str, Handler)] = &[("session", run_session), ("link", run_link)];

/// A `gs-trace/1` document (docs/technical/test-schemas.md): replays `steps` and returns one
/// action list per step. A config with `alarm_after_ms` is a `Link`, otherwise a `Session`.
pub(super) fn eval_trace(trace: &Value, schema: &Value) -> Result<Value, String> {
    if schema != "gs-trace/1" {
        return Err(format!("unsupported trace schema {schema}"));
    }
    let case = Case(trace);
    let is_link = trace
        .get("config")
        .is_some_and(|c| c.get("alarm_after_ms").is_some());
    if is_link {
        run_link(&case)
    } else {
        run_session(&case)
    }
}

fn run_session(case: &Case) -> Result<Value, String> {
    replay(
        case,
        |cfg: SessionConfig| Session::new(cfg).map_err(|e| e.to_string()),
        |session, now, input: Input| session.handle(now, input),
    )
}

fn run_link(case: &Case) -> Result<Value, String> {
    replay(
        case,
        |cfg: LinkConfig| Link::new(cfg).map_err(|e| e.to_string()),
        |link, now, input: LinkInput| link.handle(now, input),
    )
}

/// Builds the machine from the case's `config`, feeds it every step (`now` and `input`) and
/// collects what it answered to each.
fn replay<Config, Machine, In, Out>(
    case: &Case,
    build: impl FnOnce(Config) -> Result<Machine, String>,
    handle: impl Fn(&mut Machine, u64, In) -> Out,
) -> Result<Value, String>
where
    Config: DeserializeOwned,
    In: DeserializeOwned,
    Out: Serialize,
{
    let config = case.0.get("config").cloned().ok_or("missing config")?;
    let mut machine = build(serde_json::from_value(config).map_err(|e| e.to_string())?)?;
    let steps = case
        .0
        .get("steps")
        .and_then(Value::as_array)
        .ok_or("missing steps")?;
    let mut results = Vec::with_capacity(steps.len());
    for step in steps {
        let now = step.get("now").and_then(Value::as_u64).ok_or("step.now")?;
        let input = step.get("input").cloned().ok_or("step.input")?;
        let input = serde_json::from_value(input).map_err(|e| e.to_string())?;
        results.push(to_value(handle(&mut machine, now, input))?);
    }
    Ok(Value::Array(results))
}
