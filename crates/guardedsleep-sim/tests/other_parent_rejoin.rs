//! Parent B is away past the grace period, rejoins at a probe, and parent A can claim again.

mod common;
use common::run;

// spec: parent-alerts/claim-delivered
#[test]
fn a_claim_is_offered_again_after_the_other_parent_rejoined_a_released_link() {
    run("multi-parent-claim-after-the-other-parent-rejoined");
}
