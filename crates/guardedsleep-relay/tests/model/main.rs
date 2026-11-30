//! Model-based property test: random event sequences against an independent model of rooms and
//! admission, in both admission modes.

use proptest::prelude::*;

mod frames;
mod model;
mod ops;
mod sut;

use ops::{CONNS, Op, op};
use sut::Sut;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn rooms_and_admission_hold_their_invariants(
        required in any::<bool>(),
        ops in proptest::collection::vec(op(), 1..120),
    ) {
        let mut sut = Sut::new(required);
        for o in &ops {
            sut.step(o);
        }
        for c in 0..CONNS {
            sut.close(u64::from(c));
        }
        prop_assert_eq!(sut.relay.conn_count(), 0);
        prop_assert_eq!(sut.relay.room_count(), 0);
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_never_join(
        required in any::<bool>(),
        frames in proptest::collection::vec(proptest::collection::vec(any::<u8>(), 0..200), 1..30),
    ) {
        let mut sut = Sut::new(required);
        sut.step(&Op::Connect(0, 0));
        for f in &frames {
            sut.feed(0, f);
            prop_assert!(sut.model.joined.is_empty());
        }
    }
}
