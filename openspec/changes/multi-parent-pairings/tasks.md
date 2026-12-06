# Tasks

Re-port off `origin/main` in vertical slices (schema `spec-by-example`): each slice starts with a red acceptance test marked `spec: <capability>/<slug>` for its scenarios, the planner confirms solid red, then the implementation. Salvage from the old branch `feat/multi-parent-pairings` (commits 2fc70ee8 2fdfa2ef 797f8635 1b3b14de a276ab1b and the ones listed per slice) by `git show`, never by merging it. Drop everything about named connections, saved lists, Settings -> Connections, "Add parent device" and the TURN cap of 6. Commit after each slice; `just test-affected` while iterating, mutants once at the end.

## 0. Prerequisites

- [ ] 0.1 Owner answers design.md "Open questions for the owner" 1 to 3 (ack trigger, probe refinement, talk-back switch home). Verify: `example-map.md` items marked `proposed` become `confirmed`.
- [ ] 0.2 Archive order as in proposal.md "Overlapping changes": this change before `baby-hub-five-parents` and `manage-saved-connections`; the follow-ups convert their MODIFIED copies of "Saved pairings and connection names" to ADDED. Verify: `openspec validate --all --strict`.

## 1. Slice: core hub and vectors

Salvage: `hub.rs` and the `Link` release operation (04dcc96b, 29c576cd, 1c3a949d), v3 vectors and traces (ec24a2b6, bb8a8811), resume flags (37fe8aed).

- [ ] 1.1 Red: acceptance tests for "Baby hub", "Released link", "Join window", "Parent grace period", "Rejoin", "Grace period after the baby resumes", "Link after a deliberate stop" (core unit tests, `BabyHub` with 2 links).
- [ ] 1.2 Protocol v3 additions `noise_ack`, `reopen_join`, `noise_acked_elsewhere`, optional `event` in `noise_alert`, optional `other_parent` in the status; vectors and traces blessed and reviewed.
- [ ] 1.3 `Link` release without stop notice; `BabyHub` with link-tagged inputs and actions, shared noise gate and alert log with event ids and missed events, join window, grace, last-parent rule, rejoin limit, resume flags, probe only for links trusted in this session. Talk-back's `TalkCore` lives in the hub as `add-talk-back` design section 6 says.
- [ ] 1.4 Typed `needs_pair_again` in `HubLinkStatus` (salvage 09b069c2).

## 2. Slice: shared ack and other-parent line

Salvage: parent-side `noise_ack` and `other_parent` model (513ca7c6, ff910d56).

- [ ] 2.1 Red: tests for "Shared noise acknowledgment", "Limits of shared acknowledgment", "Other parent status", "Pair again per parent device".
- [ ] 2.2 Parent `Link` sends `noise_ack` on the confirmed trigger (design question 1), handles `noise_acked_elsewhere` without counting it as a reaction, hides the line while its own link is down.

## 3. Slice: facades and simulation

Salvage: ffi and wasm facades (b157db11, 4fc0b600), sim scenarios (e4256e77, ccb2653e).

- [ ] 3.1 Red: sim scenarios: both join, one never joins and stays closed, one drops 3 min and 6 min, release without stop notice, last parent drops, remote rejoin, shared ack incl. stale ack and continuing noise, Pause not shared, test during noise, resume with two parents, log canary with two PSKs.
- [ ] 3.2 `BabyHub` through `ffi` and `wasm`. Verify: `just api-check`, WASM conformance.

## 4. Slice: Android

Salvage: per-track audio (54f9cf27), multi-record store parts only (12887383, 3a130188; drop names, default and caps).

- [ ] 4.1 Red: JVM tests for "Audio per parent link", "New attempts start with audio off", "One stored pairing per role" (forget one), `LinkController` with two runners and resume flags.
- [ ] 4.2 One `AudioSource`, one track per `PeerConnection`, `set_mic` per link, probe closes other links with a 300 ms tail; use `quiet-link-no-rtp` per-sender detach.
- [ ] 4.3 Baby `PairingStore` as sealed records with own alias and local id (existing slot migrates); one `BabyHub` and one runner per parent pairing; touch-wake count, other-parent line, "Acknowledged on the other parent device"; the rejoin control as decided by the owner. No Settings page.
- [ ] 4.4 LAN admission: one key per held pairing, as a delta in `add-offline-lan` and built when that change is. Verify: `openspec validate --strict`.

## 5. Slice: web parent

Salvage: web other-parent line (f6a70111, fde8d899).

- [ ] 5.1 Red: Vitest and contract mirror test for the other-parent line and shared acknowledgment; then the stores. Web baby unit stays single.

## 6. Slice: i18n

- [ ] 6.1 Copy in all locales (`machineTranslated`); shared-acknowledgment and other-parent keys are `critical`. Verify: `just gen`, `just lint-text`.

## 7. Slice: gate

- [ ] 7.1 Three-device emulator scenario: both parents join, B drops 6 min then escalates on its own phone, A acknowledges and B stops ringing, rejoin, canary scan with two PSKs; battery and bytes for 30 min with one parent absent noted in design.md.

## 8. Docs

- [ ] 8.1 `AGENTS.md` section 9 multi-parent row (2 connected parent links via separate pairings; saved count in the follow-ups); `docs/backlog.md` remainder (more than 2 parents, join requests without QR).

## Workflow follow-up

- From `redesign-calm-ui`: the other-parent status is a banner directly below weak connection in "Banner priority on the monitor".
- From `rework-noise-alerting`: only Pause and Listen are reactions on main; see design question 1 before building slice 2.
