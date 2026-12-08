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
        "peer_absent",
        "media_blocked",
        // security_warning keys
        "wrong_key_attempt",
        "unknown_parent_attempt",
        "talk_audio_outside_grant",
        // sticky causes (`LinkStatus::cause`) that tell the user to pair again
        "pair_again",
        "baby_unrecognised",
        // hint keys (`LinkEvent::Hint`)
        HINT_CLOCK_SKEW,
        HINT_RECOVERY,
        // offline LAN copy (`add-offline-lan` 2.3): catalogued, but no core path emits these
        // yet; the clients that surface a blocked or unrecoverable LAN will look them up.
        "lan_recovery_impossible",
        "lan_recovery_impossible_details",
        "lan_client_isolation",
        "lan_client_isolation_details",
    ]
}
