//! Cases of the wire parsers: relay messages, the admission challenge and DataChannel messages.

use serde_json::Value;

use super::Handler;
use super::case::{Case, to_value};
use crate::protocol::{
    parse_challenge, parse_client_message, parse_data_message, parse_data_message_v2_legacy,
    parse_server_message,
};

pub(super) const KINDS: &[(&str, Handler)] = &[
    ("parse_server", parse_server),
    ("parse_client", parse_client),
    ("parse_challenge", parse_challenge_case),
    ("parse_data", parse_data_v2),
    ("parse_data_v3", parse_data_v3),
];

fn parse_server(case: &Case) -> Result<Value, String> {
    to_value(parse_server_message(case.str("raw")?))
}

fn parse_client(case: &Case) -> Result<Value, String> {
    to_value(parse_client_message(case.str("raw")?))
}

fn parse_challenge_case(case: &Case) -> Result<Value, String> {
    to_value(parse_challenge(case.str("raw")?))
}

fn parse_data_v2(case: &Case) -> Result<Value, String> {
    to_value(parse_data_message_v2_legacy(case.str("raw")?))
}

fn parse_data_v3(case: &Case) -> Result<Value, String> {
    to_value(parse_data_message(case.str("raw")?))
}
