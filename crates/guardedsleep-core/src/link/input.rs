//! What the platform feeds into the link.

use super::LinkInput;

impl LinkInput {
    /// The baby platform's talk-back settings: local to the platform, kept across `stop` and
    /// accepted before `start`.
    pub(super) fn is_talk_setting(&self) -> bool {
        matches!(
            self,
            LinkInput::SetTalkBack { .. }
                | LinkInput::SetTalkMuted { .. }
                | LinkInput::SetRawCapture { .. }
        )
    }
}
