//! The UI message keys of the core, for the i18n check.

/// Hint keys (`LinkEvent::Hint`); also in [`message_keys`].
pub(super) const HINT_CLOCK_SKEW: &str = "clock_skew";
pub(super) const HINT_RECOVERY: &str = "recovery_path_unavailable";

/// Every UI key the core can put into a `LinkStatus` (`key`, `cause`) or a `security_warning`
/// event. The i18n check verifies that each one exists in `locales/en.json`.
pub fn message_keys() -> &'static [&'static str] {
    &[
        // failed_needs_user keys
        "pairing_key_mismatch",
        "update_required",
        // cause hints from escalation level 2
        "server_unreachable",
        "lan_unreachable",
        "peer_absent",
        "media_blocked",
        // security_warning keys
        "wrong_key_attempt",
        "unknown_parent_attempt",
        "talk_audio_outside_grant",
        // sticky causes (`LinkStatus::cause`) that tell the user to pair again
        "pair_again",
        "baby_unrecognised",
        // `parent-manager-role`: a removed device, and a baby device silent for 24 hours
        "removed",
        "baby_unreachable",
        // hint keys (`LinkEvent::Hint`)
        HINT_CLOCK_SKEW,
        HINT_RECOVERY,
    ]
}
