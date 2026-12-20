//! Parent B is away past the grace period, rejoins at a probe, and is told the child state of parent A.

mod common;
use common::run;

// spec: link-supervision/a-parent-joins-during-a-state
#[test]
fn a_child_state_reaches_the_other_parent_after_it_rejoined_a_released_link() {
    run("child-state-after-the-other-parent-rejoined");
}
