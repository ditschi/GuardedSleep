//! The rooms, the key and the frames of the run.

use guardedsleep_core::protocol::Role;
use serde_json::json;

pub const ROOMS: [&str; 2] = ["AAAAAAAAAAAAAAAAAAAAAA", "BBBBBBBBBBBBBBBBBBBBBB"];
/// Only the first room has an admission key registered.
pub const PSK: [u8; 32] = [3; 32];
/// A key nobody registered, for answers that must fail.
pub const WRONG_PSK: [u8; 32] = [4; 32];

pub fn role_of(baby: bool) -> Role {
    if baby { Role::Baby } else { Role::Parent }
}

pub fn hello_frame(role: Role, room: usize) -> String {
    json!({"type":"hello","role":role.as_str(),"roomId":ROOMS[room],"protocolVersion":3})
        .to_string()
}

pub fn admit_frame(role: Role, room: usize, mac: &str) -> String {
    json!({"type":"admit","role":role.as_str(),"roomId":ROOMS[room],"protocolVersion":3,"mac":mac})
        .to_string()
}

pub fn signal_frame(room: usize) -> String {
    json!({"type":"signal","roomId":ROOMS[room],"payload":{"x":1}}).to_string()
}
