# Tasks

Values and seams: `example-map.md`. Every test that proves a scenario carries `spec: pairing/<slug>`. A guard test that passes at once is reported as a guard; a guard that fails is a new divergence and goes to the owner before any code change.

## 0. Coordination

- [x] 0.1 Before archiving: if another active change has meanwhile added a block for a requirement this change modifies, rebase the block of whichever change archives second on the archived text, keeping both sides. Verify: `openspec validate --all --strict`.

## 1. Slice: markers on existing tests

- [x] 1.1 Add markers (no logic change) for the scenarios of the main spec that an existing test already proves, including the requirements owned by other changes (Q1): Second parent in the room, Attacker holds the PSK and every relayed envelope, Man in the middle after pairing, Forget on the baby device, Man in the middle keeps cycling the parent, PSK holder poses as the baby during an outage, Acknowledgement lost before a parent restart, Code expires, Invite built by the baby device, Foreign QR code, Link-local address, Too many relays, Room id from a known PSK, Reflected proof, Fingerprint hidden in another line, DTLS runs against another certificate, Wrong code, Pasted code in the UI, Mailbox update stored, Forget on the baby unit, Other role kept, Release build with a ws:// URL, Cut-off paste, Both directions paired. Sharpen weak assertions; a sharpened assertion that fails moves to its slice. Verify: `just spec-check` lists only the scenarios of slices 2–5 as untested.
- [x] 1.2 Commit

## 2. Slice: invite codec (core)

- [x] 2.1 Red or guard (`crates/guardedsleep-core/src/invite` tests and conformance vectors): Relay given as an IP address (IPv4 and bracketed IPv6); Invite over the size limit (300 / 301 bytes); Loopback in a release build (dev loopback off and on); Unknown field; Expiry boundary (`x` / `x - 1`); Empty paste (`""`, whitespace).
- [x] 2.2 Green: reject IP literals in `r:` (P2); negative vectors through every binding; `just api-snapshot` only if the binding surface changes.
- [x] 2.3 Commit Done 2026-12-07: the slice is on `main`.

## 3. Slice: fingerprint and proofs (core)

- [x] 3.1 Red or guard: Only a hidden fingerprint (extractor returns none, `link_pair` attempt fails with `fingerprint_invalid`); rename `fingerprint_inside_another_line_is_invalid` to say the hidden value is ignored; Warnings are rate limited (0 / 100 000 / 299 999 / 300 000 ms, baby `unknown_parent_attempt`, plus one parent `wrong_key_attempt` case); Secret never reached the baby (sharpened: `baby_unrecognised` after the 3rd untagged baby envelope, not the 2nd; baby `pair_again`).
- [x] 3.2 Green where red, after owner confirmation; commit

## 4. Slice: Android platform

- [x] 4.1 Red or guard (JVM): Baby unreachable during pairing (`RunListener`, 19 999 / 20 000 ms, nothing stored); Keystore busy at start (`PairingStore` keeps the record, next start succeeds); Key lost (record deleted, re-pair shown); `PairingPayload` passes dev loopback only in debug.
- [x] 4.2 Green where red; commit

## 5. Slice: web

- [x] 5.1 Red or guard (Vitest, `pairing-keeper`): Baby unreachable during pairing (19 999 / 20 000 ms); markers for Cut-off paste and Empty paste through the WASM binding.
- [x] 5.2 Green where red; commit

## 6. Close

- [x] 6.1 `just spec-check` green for this change; `just mutants` on the changed core code (zero survivors unless listed).
- [x] 6.2 refactor-scout in diff mode if the diff exceeds ~50 code lines; accepted findings fixed.
- [x] 6.3 `just lint`, `just test`; PR (ask the owner before merging). Done 2026-12-07: merged to `main` with a green `ci-ok`.
