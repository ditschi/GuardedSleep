# Security notes, parent-invites-parent (for the independent Critical Reviewer)

## Slice 1/2 core (hub + link)

- No new crypto. No new MAC, HKDF info string or key. The invited device pairs through the
  existing first-pin flow (`pin_first_parent`); the PSK of the new pairing is drawn by the
  platform (as for a baby invite) and travels only inside `invite_offer` over the trusted,
  DTLS-protected DataChannel to the manager, then as QR on the manager's screen.
- `invite_offer` text holds the PSK: redacted in `Debug` of link inputs/actions
  (`link/redact.rs`, test `the_invite_text_never_shows_in_debug_output`); `HubInput::OpenInvite`
  and `LinkEvent::InviteOffered` carry `InviteText`, whose `Debug` is redacted.
- Pending link lives outside `BabyHub::links`: no audio, no mic action (`SetMicEnabled`,
  `ProbeTone` dropped), no status, no gate, no grace. Id is never reused (`invite.made`).
- The first pin is held in memory only (`HeldPin`, zeroized on drop) until the manager answers
  "Add"; nothing is persisted before (`ParentPinned` only after confirm). A second device that
  proves the invite burns it (`Burned`). Expiry 5 min, 2 min after a device joined.
- Check code: 4 digits drawn from the in-core CSPRNG, independent of any key; shown on the new
  device and sent as `check` in `parent_pin` (inside the already-authenticated channel). It is a
  human check only, not a secret and not key material. Every parent now emits `check_code`
  (conformance vectors and traces were re-blessed; diffs: extra event, `check` field, shifted RNG).
- Authorization: only `manager_connected()` links record an `Invite*` ask (same gate as manage
  places); shared per-night budget `manage_changes`; <= 10 saved; one open invite.
- Open for review: the joiner learns of a refusal only as an outage (no new authenticated "no"
  message, to avoid new crypto).
