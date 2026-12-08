# Tasks

Re-port off `origin/main` in vertical slices (schema `spec-by-example`), each cut through core and simulation first: a red acceptance test marked `spec: <capability>/<slug>`, the planner confirms solid red, then the implementation. The old branch `feat/multi-parent-pairings` is **reference, not a cherry-pick source**: `hub.rs` predates main's talk module and `connected_since_start`, so read it with `git show` (commits 04dcc96b 29c576cd 1c3a949d for the hub, ec24a2b6 bb8a8811 for vectors and traces, b157db11 4fc0b600 for facades, e4256e77 ccb2653e for sim, 54f9cf27 for per-track audio, f6a70111 fde8d899 for the web line, 2fc70ee8 2fdfa2ef 797f8635 1b3b14de a276ab1b for the store) and write fresh code. Drop everything about named connections, saved lists, Settings -> Connections, "Add parent device" and the TURN cap. Facades (`ffi`, `wasm`, `just api-check`) and i18n keys fold into the slice that first needs them. Commit after each slice; mutants once at the end.

Rough size (implementer, one slice at a time): a L, b M, c M, d S (superseded by g), e M, f S, g M, plus the TalkCore lift (1.4) M. Slices a to d are core and sim; e and f cross Android, web and the gate.

## 0. Prerequisites

- [x] 0.1 Owner answers design.md "Open questions for the owner"; `proposed` items in `example-map.md` become `confirmed`. (owner answered every open question and confirmed examples on 2026-12-06, PR #170)
- [x] 0.2 Archive order as in proposal.md "Overlapping changes": this change before `baby-hub-five-parents` and `manage-saved-connections`.
- [x] 0.2b After `add-talk-back`, `quiet-link-no-rtp`, `add-offline-lan` and `complete-scenarios-link-supervision` archive (or this one archives first and they re-copy), re-copy the current text of every MODIFIED requirement here that another change also touches ("Never give up while monitoring", "Deliberate stop is not an outage", "Process death", "Baby unit status on touch-wake") and re-run `openspec validate --all --strict`.

## 1. Slice a: two pairings, both trusted, noise reaches both

- [x] 1.1 (built in #179) Red: tests for "Baby hub", "Two parent pairings", "Third parent device" (pairing store refuses a third before monitoring; `BabyHub::new` never fails the start), "Same event on both parents", "Audio per parent link" scenarios in core and `guardedsleep-sim`.
      Scenarios: `link-supervision/two-parent-pairings`, `pairing/third-parent-device`.
- [x] 1.2 (built in #179 and #180, #181: optional `event` in `noise_alert`, `noise_ack`, `noise_ack_result`, `reopen_join`, `noise_acked_elsewhere`, `noise_claim_ended`, `other_parent`, all with conformance vectors) Protocol v3 additions `noise_ack`, `reopen_join`, `noise_acked_elsewhere`, optional `event` (nonce plus counter) in `noise_alert`, optional `other_parent` in the status; vectors and traces blessed and reviewed.
- [x] 1.3 (built in #179; one gate per link on the same samples with one event id, not yet a shared gate object; the test-during-noise scenario was dropped because main has no baby-side probe tone) `BabyHub` skeleton: `LinkId`-tagged inputs and actions, one shared noise gate and alert log, `set_mic { link, enabled }`; `ffi` and `wasm` facades and API snapshots.
- [x] 1.4 (built in #191: the hub owns one `TalkArbiter`, lent to each link; `talker: other` is covered by the arbiter unit test `admission.rs` and one-link talk-back tests stay green; no hub-level two-link talk test) TalkCore lift: move main's baby-side `TalkCore` and talk playback actions into the hub, one per hub, `talker: other` for the other link (see `add-talk-back` design section 6). Verify: talk-back tests stay green with one link.
- [x] 1.5 (built in #191; the secondary link's status and the "2 of 2" line follow with slice e, the libwebrtc per-sender switch is not yet proven at the gate) Android: baby `PairingStore` as sealed records (own Keystore alias, local id, migration of the single slot); one `BabyHub` and one `LinkRunner` per parent pairing; one `AudioSource` with one track per `PeerConnection` (per-sender detach from `quiet-link-no-rtp`, probe closes other links with a 300 ms tail, `noise_alert` still sent). No Settings page.

## 2. Slice b: release, grace, last parent

- [x] 2.1 Red: "Released link" (no stop notice), "Parent grace period" incl. "Both drop within A's grace", "One of two parents stops", "Last parent drops", "Link after a deliberate stop" in sim.
- [x] 2.2 `Link` release operation and hub grace and last-parent rules (cancel grace timers when the last trusted link drops; new grace for a link still down). Verify: proptest over drop and return orders: no link is released while no link is trusted.
- [x] 2.3 Typed `needs_pair_again` for a pin mismatch ("Pin mismatch"). Verify: sim and the `HubLinkStatus` vector.
- [x] 2.4 Relay limits: a test that the baby's two rooms from one address (two rooms, one socket per mailbox, including a baby restart) stay inside the "Resource and rate limits" of `signaling-relay` (16 sockets, 10 new rooms, 20 joins per minute per IP).

## 3. Slice c: join window, probe and rejoin

- [x] 3.1 Red: "Join window" (second parent stays away, nobody connects, late second parent), "Released link" probe and "Never-trusted link stays closed", "Rejoin limits", "Grace period after the baby resumes", "Released parent returns after baby restart".
- [x] 3.2 Join window, probe only for links with `trusted_in_session`, `reopen_join` (no overlap, no-op without released links), resume flag and `trusted_in_session` persisted by the platform (design section 2). Android `LinkController` persists both; the baby unit's rejoin control is not built here (owner, 2026-12-06). Late-B hint: `baby-hub-five-parents`.

## 4. Slice d: noise gate and missed events

- [x] 4.1 (built in #203 stack) Red: "Missed events after rejoin" and "Same event on both parents" (shared gate, event ids with per-start nonce). (sim scenario `multi-parent-missed-events-after-rejoin`; "Same event" already covered by the slice a scenario plus a nonce-per-start guard in `baby_hub.rs`)
- [x] 4.2 Shared gate and alert log in the hub; the claim itself is slice g. (hub `AlertLog` records each event once; a released link restarts with the events since its release and sends them in the existing `missed_events` message after re-verify, never as a `noise_alert`; one hub gate runs on each level sample and fans the outcome and event id out to every running link, a link that starts mid-noise joins the open event)

## 5. Slice e: other-parent line and touch-wake count (Android and web)

- [x] 5.1 Red: contract and screen tests for "Other parent status" and the touch-wake count ("One of two connected"); Vitest and contract mirror for the web parent (web baby unit stays single).
- [x] 5.2 Compose other-parent line; touch-wake count; Svelte stores and component. i18n keys in all locales (`machineTranslated`), other-parent keys `critical`. Verify: `just gen`, `just lint-text`.

## 6. Slice f: gate and docs

- [x] 6.1 Three-device emulator scenario: both parents join, B drops 6 min then escalates on its own phone, A claims and B's tone stops, rejoin, canary scan with two PSKs; battery and bytes for 30 min with one parent absent noted in design.md. Built as the opt-in AC-13 gate phase (`GATE_ONLY=multi`, PR #222); two local runs stopped on host load before any product step, so the run is owed on a quiet machine (owner 2026-12-08: archive now, backlog `PLANNED`).
- [x] 6.2 `AGENTS.md` section 9 multi-parent row (2 connected parent links via separate pairings; saved count in the follow-ups); `docs/backlog.md` remainder.

## 7. Slice g: going-to-the-baby claim (size M)

- [x] 7.1 Red (sim, then contract): "Claim during an alert", "Single parent connected", "Claim from the lock screen", "Other phone goes quiet", "Claim expires while still loud", "Claimer link drops", "New event after a claim", "Pause is not shared", "Listen is not a claim", "Claim from before a baby restart is ignored", "Connection alarm stays", "Claim not delivered", "Claim delivered", each marked `spec: parent-alerts/<slug>`.
      Scenarios: `parent-alerts/claim-during-an-alert`, `parent-alerts/single-parent-connected`, `parent-alerts/claim-from-the-lock-screen`, `parent-alerts/other-phone-goes-quiet`, `parent-alerts/claim-expires-while-still-loud`, `parent-alerts/claimer-link-drops`, `parent-alerts/new-event-after-a-claim`, `parent-alerts/pause-is-not-shared`, `parent-alerts/listen-is-not-a-claim`, `parent-alerts/claim-from-before-a-baby-restart-is-ignored`, `parent-alerts/connection-alarm-stays`, `parent-alerts/claim-not-delivered`, `parent-alerts/claim-delivered`.
- [x] 7.2 (built in #180 and #181: `hub/mod.rs` claim, `CLAIM_TTL_MS`, lapse on drop and restart, `link/claim.rs` `on_claim_noise` and `on_claimed_elsewhere`, `other_parent` in the status, `ClaimNoise` in the ffi input) Core: hub `CLAIM_TTL_MS = 180000` on the hub clock, claim state per event, lapse on claimer link drop and on restart, `second parent connected` flag in the status, delivered answer to the claimer; parent `Link` sends `noise_ack` only for a claim and stops the own alarm; the other phone stops tone and vibration until its next step or expiry. No platform timers. Facades and API snapshots.
- [x] 7.3 Contract and UI: claim flag in `UiContract`, button on the alert screen and the notification action (works from the lock screen like Pause), "going to the baby" line, delivered / not delivered; Svelte stores mirror. Copy keys in `locales/en.json` and the other locales as in design section 2 (Claim), tagged `critical`; no "crying" wording.

## 8. Slice h: baby-side probe tone (design 4.1; size S-M)

- [x] 8.1 Red: sim scenario `multi-parent-test-during-noise` ("Test during noise", "Noise alert during another link's probe"); a unit test for the hub probe window (`probe_until` plus the 300 ms tail); a guard test that a test never feeds the gate (`noise_alert{probe:true}` carries the room level, no real event). Stop at red. (built in #188: core `hub/probe.rs` tests, sim `multi-parent-test-during-noise.json` and `multi-parent-noise-alert-during-a-probe.json`.)
- [x] 8.2 Core: `PROBE_TONE_*` constants, `ProbeTone { link, hz, ms, rms }` from `on_probe_test` (the asking link's microphone path opens for the tone), hub probe window that holds every other link closed until the tail has passed and releases it, cleared on A's drop and restart; message keys only. The existing test `the_baby_phone_stays_silent_during_a_test` is amended to "plays nothing, no speaker". Binding mirrors (ffi `remote_types.rs`, wasm/web `types.ts`, Kotlin `DispatchCoverageTest`), `just api-snapshot`. (built in #188: core `hub/probe.rs`, `PROBE_TONE_*`, `ProbeTone`.)
- [x] 8.3 Android: `CaptureTap` renders the tone after measuring the real RMS (not debug-only), with the action's values; stops on link drop; JVM test with a fake clock that the measured RMS excludes the tone. Builds `:platform`. (built in #188: Android `ProbeTone` and `CaptureTap`.)
- [x] 8.4 Web baby: the capture path mixes the same tone the same way (measure first, values from the core action through the wasm binding); Vitest that the measured RMS excludes the tone. Runs `svelte-check`. (built in #188: web `web-media.ts`.)
- [x] 8.5 `parent-alerts` "Test alert" delta in `specs/` (the baby phone plays nothing; the tone enters only the asking parent's audio stream). (built in #188: `parent-alerts` "Test alert" delta present in `specs/`.)

## Workflow follow-up

- From `redesign-calm-ui`: the other-parent status is a banner directly below weak connection in "Banner priority on the monitor".
- From `rework-noise-alerting`: only Pause and Listen are reactions on main; the claim of slice g is a third reaction on the claimer's phone only.
- Follow-up "Test during noise" (spec vs. main): resolved by slice h (#188), which added the baby-side probe tone (design 4.1); the sim scenario `multi-parent-test-during-noise` is back.
