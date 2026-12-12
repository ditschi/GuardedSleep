//! The grouped handler of `handle.rs` that owns each input.

use super::LinkInput;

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
pub(super) fn group_of(input: &LinkInput) -> Group {
    match input {
        LinkInput::WallClock { .. } => Group::Handle,
        LinkInput::Start { .. }
        | LinkInput::Stop
        | LinkInput::AcknowledgeAlarm
        | LinkInput::AcknowledgePeerStopped
        | LinkInput::KeepTrying
        | LinkInput::NetworkAvailable
        | LinkInput::Tick => Group::Lifecycle,
        LinkInput::MailboxOpened { .. }
        | LinkInput::MailboxClosed { .. }
        | LinkInput::MailboxFrame { .. }
        | LinkInput::LanCandidate { .. }
        | LinkInput::LanListener { .. }
        | LinkInput::LanListenerStopped => Group::Mailbox,
        LinkInput::AttemptLocalDescription { .. }
        | LinkInput::AttemptLocalIce { .. }
        | LinkInput::AttemptDataOpen { .. }
        | LinkInput::AttemptDataMessage { .. }
        | LinkInput::AttemptDataClosed { .. }
        | LinkInput::AttemptDtlsFingerprint { .. }
        | LinkInput::AttemptPcState { .. }
        | LinkInput::IceStats { .. }
        | LinkInput::RtpLoss { .. } => Group::Attempt,
        LinkInput::AudioLevel { .. }
        | LinkInput::DeviceStatus { .. }
        | LinkInput::QuietApplied { .. }
        | LinkInput::QuietSendLeak { .. }
        | LinkInput::AudioResumeFailed
        | LinkInput::SetOtherParent { .. }
        | LinkInput::SetManageInfo { .. }
        | LinkInput::SetNoiseGate { .. } => Group::Baby,
        LinkInput::SetListen { .. }
        | LinkInput::RequestProbe
        | LinkInput::SetAlertSetting { .. }
        | LinkInput::SetAdaptStartVolume { .. }
        | LinkInput::SetFixedStartLevel { .. }
        | LinkInput::SetMicrophoneAllowed { .. }
        | LinkInput::SetSpeakerRoute { .. }
        | LinkInput::AmbientFrames { .. }
        | LinkInput::AmbientUnavailable
        | LinkInput::StartPause { .. }
        | LinkInput::ChangePause { .. }
        | LinkInput::EndPause
        | LinkInput::UndoPause
        | LinkInput::RestorePause { .. }
        | LinkInput::SetSoftAlert { .. }
        | LinkInput::RestoreSoftWindow { .. }
        | LinkInput::AcknowledgeNoise
        | LinkInput::ClaimNoise
        | LinkInput::RequestRejoin
        | LinkInput::RequestManageList
        | LinkInput::RemoveParentDevice { .. }
        | LinkInput::RequestInvite
        | LinkInput::CancelInvite
        | LinkInput::ConfirmInvite { .. }
        | LinkInput::RequestQuiet => Group::Parent,
        LinkInput::SetTalk { .. }
        | LinkInput::TalkMicAttached
        | LinkInput::TalkMicFailed
        | LinkInput::AlertPreemptsTalk => Group::ParentTalk,
        LinkInput::TalkChimeDone { .. }
        | LinkInput::SetTalkBack { .. }
        | LinkInput::TalkSettingsOpened
        | LinkInput::SetTalkMuted { .. }
        | LinkInput::SetRawCapture { .. }
        | LinkInput::TalkRtpOutsideGrant { .. }
        | LinkInput::TalkLevel { .. } => Group::BabyTalk,
    }
}
