//! The random events a run feeds to the relay.

use proptest::prelude::*;

/// Connections a run may use (ids `0..CONNS`).
pub const CONNS: u8 = 6;

#[derive(Debug, Clone)]
pub enum Op {
    Connect(u8, u8),
    Hello(u8, bool, usize),
    Admit {
        conn: u8,
        baby: bool,
        room: usize,
        good: bool,
    },
    Signal(u8, usize),
    Garbage(u8),
    Close(u8),
    Pong(u8),
    Tick(u32),
}

pub fn op() -> impl Strategy<Value = Op> {
    let c = 0..CONNS;
    prop_oneof![
        (c.clone(), 0u8..3).prop_map(|(c, k)| Op::Connect(c, k)),
        (c.clone(), any::<bool>(), 0usize..2).prop_map(|(c, b, r)| Op::Hello(c, b, r)),
        (c.clone(), any::<bool>(), 0usize..2, any::<bool>()).prop_map(
            |(conn, baby, room, good)| Op::Admit {
                conn,
                baby,
                room,
                good
            }
        ),
        (c.clone(), 0usize..2).prop_map(|(c, r)| Op::Signal(c, r)),
        c.clone().prop_map(Op::Garbage),
        c.clone().prop_map(Op::Close),
        c.prop_map(Op::Pong),
        (0u32..20_000).prop_map(Op::Tick),
    ]
}
