//! The audio-direction rule of the SDPs: the monitoring line first, the talk line second.

use super::audio_scan::{Dir, audio_lines};
use crate::protocol::Role;

/// The audio-direction rule of every local description on the `Link` path: exactly two audio
/// m-lines, the monitoring line first and the talk line second. Baby: `sendonly` and `recvonly`.
/// Parent: `recvonly` and `sendonly` or `inactive` (port 0 counts as `inactive`). Returns the
/// failure key (`baby_sdp_bad_direction`, `parent_sdp_bad_direction`) for anything else.
pub fn check_local_audio_lines(role: Role, sdp: &str) -> Result<(), &'static str> {
    let lines = audio_lines(sdp);
    let ok = match (role, lines.as_slice()) {
        (Role::Baby, [monitor, talk]) => monitor.is(Dir::SendOnly) && talk.is(Dir::RecvOnly),
        (Role::Parent, [monitor, talk]) => {
            monitor.is(Dir::RecvOnly)
                && matches!(talk.effective(), Some(Dir::SendOnly | Dir::Inactive))
        }
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(match role {
            Role::Baby => "baby_sdp_bad_direction",
            Role::Parent => "parent_sdp_bad_direction",
        })
    }
}

/// Baby: reads the parent's answer. `Ok(true)` when the talk line is `sendonly` (the parent can
/// talk), `Ok(false)` when it is `inactive`, rejected or missing, `Err` when the monitoring line is
/// not `recvonly` (the parent would send on it) or the answer has more lines than the offer.
pub(super) fn read_remote_answer(sdp: &str) -> Result<bool, &'static str> {
    const BAD: &str = "parent_sdp_bad_direction";
    match audio_lines(sdp).as_slice() {
        [monitor] if monitor.is(Dir::RecvOnly) => Ok(false),
        [monitor, talk] if monitor.is(Dir::RecvOnly) => Ok(talk.is(Dir::SendOnly)),
        _ => Err(BAD),
    }
}
