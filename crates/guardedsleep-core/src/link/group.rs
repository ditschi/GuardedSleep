//! The grouped handler of `handle.rs` that owns each input.
// aihealth: disable=large_method -- one flat routing table with no wildcard, so that a new input variant fails to compile; splitting it would need a wildcard arm

use super::LinkInput as I;
use Group as G;

/// The handler an input is routed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    /// Taken by `handle` itself before `dispatch` (the wall clock setter).
    Handle,
    Lifecycle,
    Mailbox,
    Attempt,
    Baby,
    Parent,
    ParentTalk,
    BabyTalk,
}

/// The handler that owns `input`. No wildcard: a new variant fails to compile here, which is the
/// reminder to route it.
pub(super) fn group_of(input: &I) -> Group {
    match input {
        I::WallClock { .. } => G::Handle,
        I::Start { .. }
        | I::Stop
        | I::AcknowledgeAlarm
        | I::AcknowledgePeerStopped
        | I::KeepTrying
        | I::NetworkAvailable
        | I::Tick => G::Lifecycle,
        I::MailboxOpened { .. }
        | I::MailboxClosed { .. }
        | I::MailboxFrame { .. }
        | I::LanCandidate { .. }
        | I::LanListener { .. }
        | I::LanListenerStopped => G::Mailbox,
        I::AttemptLocalDescription { .. }
        | I::AttemptLocalIce { .. }
        | I::AttemptDataOpen { .. }
        | I::AttemptDataMessage { .. }
        | I::AttemptDataClosed { .. }
        | I::AttemptDtlsFingerprint { .. }
        | I::AttemptPcState { .. }
        | I::IceStats { .. }
        | I::RtpLoss { .. } => G::Attempt,
        I::AudioLevel { .. }
        | I::DeviceStatus { .. }
        | I::QuietApplied { .. }
        | I::QuietSendLeak { .. }
        | I::AudioResumeFailed
        | I::SetOtherParent { .. }
        | I::SetManageInfo { .. }
        | I::SetNoiseGate { .. }
        | I::RestoreOwnGate { .. }
        | I::SetAudioTail { .. } => G::Baby,
        I::SetListen { .. }
        | I::RequestProbe
        | I::SetAlertSetting { .. }
        | I::SetAdaptStartVolume { .. }
        | I::SetFixedStartLevel { .. }
        | I::SetMicrophoneAllowed { .. }
        | I::SetSpeakerRoute { .. }
        | I::AmbientFrames { .. }
        | I::AmbientUnavailable
        | I::StartPause { .. }
        | I::ChangePause { .. }
        | I::EndPause
        | I::UndoPause
        | I::RestorePause { .. }
        | I::SetSoftAlert { .. }
        | I::RestoreSoftWindow { .. }
        | I::AcknowledgeNoise
        | I::ClaimNoise
        | I::RequestRejoin
        | I::RequestManageList
        | I::RemoveParentDevice { .. }
        | I::RequestInvite
        | I::CancelInvite
        | I::ConfirmInvite { .. }
        | I::RequestQuiet
        | I::RequestNoiseGate { .. }
        | I::UndoNoiseGate => G::Parent,
        #[cfg(test)]
        I::ExtendPause => G::Parent,
        I::SetTalk { .. } | I::TalkMicAttached | I::TalkMicFailed | I::AlertPreemptsTalk => {
            G::ParentTalk
        }
        I::TalkChimeDone { .. }
        | I::SetTalkBack { .. }
        | I::TalkSettingsOpened
        | I::SetTalkMuted { .. }
        | I::SetRawCapture { .. }
        | I::TalkRtpOutsideGrant { .. }
        | I::TalkLevel { .. } => G::BabyTalk,
    }
}
