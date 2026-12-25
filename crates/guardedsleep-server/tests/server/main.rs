//! End-to-end tests of the server: real sockets, started through the library entry point.

#[path = "../common/mod.rs"]
mod common;

mod bridge;
mod count;
mod discovery;
mod ice;
mod lan_address;
mod local;
mod signaling;
mod stun;
mod support;
mod web;
