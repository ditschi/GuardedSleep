# Design

Background, journeys and both review rounds: [`docs/concept/baby-unit-parent-devices.md`](../../../docs/concept/baby-unit-parent-devices.md) (owner OK 2026-12-19, O1–O5). This design covers only step 1.

## Context

Corrected after the Critical review of 2026-12-19 (Fable; full text in the session scratchpad, findings C1, I1–I9, M1–M6).

- The core emits `HubStatus { connected, total, links: Vec<HubLinkStatus> }` with one `HubLinkState` per non-tombstone link (`hub/mod.rs` `emit_status`, no `now` parameter). `grace.is_released` (`hub/grace.rs:198`) is true for every released slot, also while it is open for the probe or a rejoin window; the probe and the rejoin share one `open_until`. `is_parked` is the closed case.
- A trusted link released at the end of its grace probes at once (22:05:00–22:06:00) and then every 10 minutes (`RELEASED_PROBE_OPEN_MS`, `RELEASED_PROBE_EVERY_MS`).
- A never-trusted link (Grandma) is released when the join window closes, not refused; "places full" is decided per attempt by `places_full_for` (`mod.rs:961`) from the trusted slots and grace timers.
- While no parent is trusted, the probes do not run, so a released slot keeps whatever window it had (M2).
- Android rows come from `ConnectionUi` in `AppState` (`ConnectionBook.kt`, `UiContract.kt:830`), rendered by `RoleList` on Home and on the base branch's Manage parents screen. `BabyModel.onParentConnected` keeps one wire name without link identity (B2); `parentName` also feeds the locked kiosk headline (`BabyKioskScreen.kt:422`), `BabyStatus.kt:182-186`, `LastTalkUi` and the "Not my device" target (`BabyMonitorScreen.kt:143`).
- Base: the baby's "Manage parent devices" entry is in PR #369 (`fix/baby-screen-join-and-debug-lock`, which merged the coordinator's `fix/baby-manage-parents-entry`). This change stacks on that branch until #369 merges.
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
| `Waiting`                   | not trusted yet in this run (join window, reopen, resume) | owner question R2                                                    | no    |
| `PeerStopped`               | the parent stopped on purpose and is not released         | owner question R2                                                    | no    |
| `Failed`, `NeedsPairAgain`  | sticky failure / pin mismatch                             | owner question R2                                                    | no    |
| no session                  | baby not monitoring (Home list)                           | no status line                                                       | no    |

Because `Allowed` comes before `Released`, a row never shows "Allow" while a rejoin window is open, so the tap can never be the silent no-op of B1 (review I7).

### D3 Allow is today's rejoin

"Allow" calls the existing baby-side `reopen_join` (owner O2/D2(b)): every released link opens for 2 minutes and the tap does not count towards `MAX_PARENT_REJOINS`. No per-device rejoin.

### D4 Names line

The names come from `HubStatus.links` (state `Connected`) joined in the platform with the saved connection name through `ConnectionBook` (falling back to the numbered default), in the order the links became connected in this session. `BabyMonitorState` carries `connectedNames: List<String>`, excluded from `toString` (AGENTS.md §7.6). The locked kiosk headline, `BabyStatus`, `LastTalkUi` and "Not my device" keep `parentName` (the last pinned parent) until step 2; only the unlocked monitor line changes. Over the keyguard nothing changes (count only, `Entry.kt:334`).

### D5 Row model and entry label

One field `status: ParentDeviceStatus?` on `ConnectionUi` (null when not monitoring), no second list (review I5). The entry label becomes "Parent devices" / "Elterngeräte" (owner O1) in en and de; other locales follow the catalogue rules.

### D6 Parent hint

One more line in the existing 5-minute prompt card and troubleshooter, shown by Android and web parents whatever the baby's platform; no new notification and no timer. Its key sits outside the critical patterns of `locales/critical.json` (it is advice, not a safety state), so locales may fall back to English.

### D7 Gate and tests that tap the baby button

AC-13g and `open-rejoin-window.yaml` open the rejoin from the parent (`parent_let_another_join`) instead, because with both places held there is no Allow; `LetAnotherJoinTests` keeps only the parent case and gains a baby Allow case.

### Privacy and layers

No new data leaves a device; names stay local and never reach the lock screen; no wire or relay change; no new dependency. Core: D1/D2. Bindings: generated types and `api.txt`. Platform: mapping and names list. UI: rows, connected line, button removed. Copy only in `locales/*.json` (row sentences non-critical).

## Risks / Trade-offs

- `PlacesFull` is recomputed at every status emission from `places_full_for`, so it needs no new state; risk: a status emission is missing when a grace timer ends (covered by a core test).
- Stacking on PR #369: merge it first; the child merges `origin/main` once after the squash (AGENTS.md §10.3).

## Discarded alternatives

- **Per-device rejoin** (open only the tapped device): owner chose today's rejoin for all released links (concept D2(a) discarded) to keep the core unchanged.
- **Keep the join button next to the list:** two ways to the same action, one of them a silent no-op (B1, B10).
- **Show "not connected since 22:00" per row:** owner answer to question 1, sentence only.
- **Platform-side status (D1 b):** violates §5.1 and cannot tell a probe from Allow.
- **`Allowed { until }` with a payload:** turns a unit enum into a data enum across UniFFI and tsify for copy that is static (review I3).
- **A second row list in `BabyMonitorState`:** two sources for one row (review I5).
