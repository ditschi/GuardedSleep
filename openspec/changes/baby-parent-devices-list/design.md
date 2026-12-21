# Design

Background, journeys and both review rounds: [`docs/concept/baby-unit-parent-devices.md`](../../../docs/concept/baby-unit-parent-devices.md) (owner OK 2026-12-19, O1–O5). This design covers only step 1.

## Context

Corrected after the Critical review of 2026-12-19 (Fable; full text in the session scratchpad, findings C1, I1–I9, M1–M6).

- The core emits `HubStatus { connected, total, links: Vec<HubLinkStatus> }` with one `HubLinkState` per non-tombstone link (`hub/mod.rs` `emit_status`, no `now` parameter). `grace.is_released` (`Grace::is_released`) is true for every released slot, also while it is open for the probe or a rejoin window; the probe and the rejoin share one `open_until`. `is_parked` is the closed case.
- A trusted link released at the end of its grace probes at once (22:05:00–22:06:00) and then every 10 minutes (`RELEASED_PROBE_OPEN_MS`, `RELEASED_PROBE_EVERY_MS`).
- A never-trusted link (Grandma) is released when the join window closes, not refused; "places full" is decided per attempt by `places_full_for` (`hub/mod.rs`) from the trusted slots and grace timers.
- While no parent is trusted, the probes do not run, so a released slot keeps whatever window it had (M2).
- Android rows come from `ConnectionUi` in `AppState` (`ConnectionBook.kt`, `ConnectionUi` in `UiContract.kt`), rendered by `RoleList` on Home and on the base branch's Manage parents screen. `BabyModel.onParentConnected` keeps one wire name without link identity (B2); `parentName` also feeds the locked kiosk headline (`BabyKioskScreen`), `BabyStatus`, `LastTalkUi` and the "Not my device" target (`BabyMonitorScreen`).
- Base: the baby's "Manage parent devices" entry is in PR #369 (`fix/baby-screen-join-and-debug-lock`, which merged the coordinator's `fix/baby-manage-parents-entry`). This change starts after #369 and after `one-quiet-rule` have merged, then merges `origin/main` once (AGENTS.md §10.3). `one-quiet-rule` removed `hub/claim.rs` and added the child-state lease (`hub/child_state.rs`); none of this change's text depends on the claim model.
- Limits (code of `one-quiet-rule`): a baby saves up to `MAX_SAVED_PARENT_LINKS` (10) parent devices plus tombstones; at most `MAX_TRUSTED_PARENT_LINKS` (2) are connected. The list shows saved links only, so it can hold up to 10 rows; tombstones and pending invites give no row.
- `baby_let_another_join` is used by the gate (`scripts/poc/gate.sh` AC-13g, `apps/android/maestro/open-rejoin-window.yaml`) and `LetAnotherJoinTests.kt`. The parent keeps `parent_let_another_join` and the `letAnotherJoin` locale key.

## Goals / Non-Goals

**Goals:** one status per saved parent from the core; rows with a sentence and "Allow" only where it acts; every connected name on the baby; the baby's join button removed; the parent hint from the 5-minute prompt on.

**Non-Goals:** forgetting a connected parent and replacing "Not my device" (`baby-forget-connected-parent`); adding a parent from the baby during monitoring (`baby-unit-invite`); the web baby (no list; its TS types follow the generated enum only); any change to grace, windows, places, probes, limits or the wire.

## Decisions

### D1 Where the row status is decided

- **(a) In the core:** `emit_status` gets `now` and decides the per-link state. Pros: logic once in the core (AGENTS.md §5.1); testable at the core and DSL seams; the probe and "allowed" can be told apart. Cons: API snapshots and TS types change.
- **(b) In `BabyModel`** from `Released` plus the time of the tap. Pros: no binding change. Cons: a platform timer mirrors the core window; the probe cannot be told apart.
- **Recommendation: (a).**

### D2 Status precedence and rows

Unit variants only (no `until` payload: the copy is static and the hub clock is monotonic; KISS, review I3). Per link, first match wins:

| Core state (`HubLinkState`) | Condition                                                 | Row sentence                                                         | Allow |
| --------------------------- | --------------------------------------------------------- | -------------------------------------------------------------------- | ----- |
| `Connected`                 | trusted, peer open                                        | "Connected now."                                                     | no    |
| `PlacesFull` (new)          | not connected and `places_full_for(link, now)`            | "Not connected. Two devices are connected; only two can be at once." | no    |
| `Allowed` (new)             | released and `now < rejoin_until`                         | "Can connect for 2 minutes. Open GuardedSleep on {name}."            | no    |
| `Released`                  | released, also during a probe                             | "Not connected."                                                     | yes   |
| `Recovering`                | trusted earlier, in grace or the last parent              | "Reconnecting by itself."                                            | no    |
| `Waiting`                   | not trusted yet in this run (join window, reopen, resume) | "Waiting for this device."                                           | no    |
| `PeerStopped`               | the parent stopped on purpose and is not released         | "Monitoring has stopped on this device."                             | no    |
| `NeedsPairAgain`            | pin mismatch                                              | "Not connected. Pair this device again."                             | no    |
| `Failed`                    | sticky failure that needs the user                        | "Not connected."                                                     | no    |
| no session                  | baby not monitoring (Home list)                           | no status line                                                       | no    |

Because `Allowed` comes before `Released`, a row never shows "Allow" while a rejoin window is open, so the tap can never be the silent no-op of B1 (review I7).

### D3 Allow is today's rejoin

"Allow" calls the existing baby-side `reopen_join` (owner O2/D2(b)): every released link opens for 2 minutes and the tap does not count towards `MAX_PARENT_REJOINS`. No per-device rejoin.

### D4 Names line

The names come from `HubStatus.links` (state `Connected`) joined in the platform with the saved connection name through `ConnectionBook` (falling back to the numbered default), in the order the links became connected in this session. `BabyMonitorState` carries `connectedNames: List<String>`, excluded from `toString` (AGENTS.md §7.6). The locked kiosk headline, `BabyStatus`, `LastTalkUi` and "Not my device" keep `parentName` (the last pinned parent) until step 2; only the unlocked monitor line changes. Over the keyguard nothing changes (count only, the keyguard count in `Entry.kt`).

### D5 Row model and entry label

One field `status: ParentDeviceStatus?` on `ConnectionUi` (null when not monitoring), no second list (review I5). The entry label becomes "Parent devices" / "Elterngeräte" (owner O1) in en and de; other locales follow the catalogue rules.

### D6 Parent hint

One more line in the existing 5-minute prompt card and troubleshooter, shown by Android and web parents whatever the baby's platform; no new notification and no timer. Copy (owner 2026-12-21): "It keeps trying by itself. If it stays disconnected: on the baby device, open Parent devices; if this device shows Allow there, tap it." Its key sits outside the critical patterns of `locales/critical.json` (it is advice, not a safety state), so locales may fall back to English.

### D7 Gate and tests that tap the baby button

AC-13g and `open-rejoin-window.yaml` open the rejoin from the parent (`parent_let_another_join`) instead, because with both places held there is no Allow; `LetAnotherJoinTests` keeps only the parent case and gains a baby Allow case.

### D8 No child state in the row

`one-quiet-rule` adds one child-state lease per baby hub (holder `LinkId`, mode, ends after 60 s holder down, 90 s stale, ceilings).

- **(a) Rows show only the connection status (this change as written).** Pros: one sentence per row from grace, places and link state; no new core output on the baby side; no new API snapshot entry; no screen exposure of who is with the child; copy stays small. Cons: a person at the baby unit cannot see why a parent device is silent.
- **(b) A `with_child` field per row** (and a suffix such as "With the child."). Pros: answers "why is nobody alerted?". Cons: second status axis per row; new core output, so `api.txt` x2, `core.d.ts`, `models.ts`, sim traces and 20 locales change; a status re-emit on every lease start and end; shows on the baby screen that a parent is with the child.
- **Recommendation: (a).** The state is shown on the two parent devices, where it is acted on.

### Privacy and layers

No new data leaves a device; names stay local and never reach the lock screen; no wire or relay change; no new dependency. Core: D1/D2. Bindings: generated types and `api.txt`. Platform: mapping and names list. UI: rows, connected line, button removed. Copy only in `locales/*.json` (row sentences non-critical).

## Risks / Trade-offs

- A child-state lease never changes a row: a holder's row follows grace, release and places only; the lease ends by its own rules (60 s down, 90 s stale, removal). A row is a connection status, not a promise of coverage: "Reconnecting by itself" (5 min grace) outlasts the 60 s lease.
- `PlacesFull` is recomputed at every status emission from `places_full_for`, so it needs no new state; risk: a status emission is missing when a grace timer ends (covered by a core test).
- Order: after #369 and `one-quiet-rule`; then one `git merge origin/main`, `just api-snapshot` regenerates `api.txt` x2 and `core.d.ts` (no hand merge). Both changes touch `hub/mod.rs` (`emit_status`, `HubLinkStatus`), `UiContract.kt` and all 20 locales; resolve row by row.

## Discarded alternatives

- **Per-device rejoin** (open only the tapped device): owner chose today's rejoin for all released links (concept D2(a) discarded) to keep the core unchanged.
- **Keep the join button next to the list:** two ways to the same action, one of them a silent no-op (B1, B10).
- **Show "not connected since 22:00" per row:** owner answer to question 1, sentence only.
- **Platform-side status (D1 b):** violates §5.1 and cannot tell a probe from Allow.
- **`Allowed { until }` with a payload:** turns a unit enum into a data enum across UniFFI and tsify for copy that is static (review I3).
- **A second row list in `BabyMonitorState`:** two sources for one row (review I5).
- **A `with_child` row field** (D8 b), and **one line above the list** ("Anna is with the child.", only while a state runs; needs holder and mode in the hub status): both discarded for this change. Add later as a small change if the owner wants it; the line must come from the lease (ends at 60 s), never from the grace status, and show nothing over the lock screen.

## Effect of one-quiet-rule (2026-12-21)

A panel (UX/PO, then Technical and Security Architect, then a Critical Reviewer) read this change against `one-quiet-rule`. Result: behaviour, examples and specs stay as confirmed; no child state in the rows (D8); `one-quiet-rule` merges first and this change only updates stale references. Names, limits, `removable()` and the lease are code of the other change; this one adds no wire message, no log line and no new setting.

Three points raised to `one-quiet-rule` (not decided here):

1. **Baby-side removal of a holder:** `removable()` (`hub/manage.rs`) refuses a lease holder, but other routes that tombstone a holder must end the lease at once.
2. **A tombstoned former holder's lease:** `link()` returns a tombstone, only `live()` filters it, and `lapse_lease` ends on `link(holder).is_none()`; the lease would linger up to 60 s. It should test `live(holder)`.
3. **Name source:** the lease text uses the hub's `parent_name` (announced by the parent), while this list shows the name saved on the baby unit; a renamed device shows two names. Prefer the saved name.
