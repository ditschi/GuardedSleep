# Design

Background, journeys and both review rounds: [`docs/concept/baby-unit-parent-devices.md`](../../../docs/concept/baby-unit-parent-devices.md) (owner OK 2026-12-19, O1–O5). This design covers only step 1.

## Context

- The core already emits `HubStatus { connected, total, links: Vec<HubLinkStatus> }` with one `HubLinkState` per non-tombstone link (`hub/mod.rs` `emit_status`). `Released` is reported only while a released slot has no open window (`grace.rs` `is_released`); during the 60 s probe and during a rejoin window the link falls back to its own state, so the platform cannot tell a probe from "allowed".
- `Recovering` does not say whether the slot is inside its grace period or is the last trusted parent; both read "Reconnecting by itself." (concept J2), so no split is needed there.
- "Places full" is decided per attempt in the hub, but not kept as a per-link state.
- Android: `BabyModel.onParentDevices` maps the status to `ParentDevicesUi(connected, total)` only; `onParentConnected` keeps the last name (B2). The coordinator's light-track branch `fix/baby-manage-parents-entry` (commit `e4bc72112`, no PR yet) adds the baby's "Manage parent devices" entry and `ManageParentsScreen` with the existing `ConnectionRow` list.
- `controller.letAnotherParentJoin()` runs `reopen_join` from the baby button (B1: no-op without a released link, no feedback).

## Goals / Non-Goals

**Goals:** one status per saved parent from the core; rows with a sentence and "Allow" only where it acts; every connected name on the baby; the baby's join button removed; the parent hint from the 5-minute prompt on.

**Non-Goals:** forgetting a connected parent and replacing "Not my device" (`baby-forget-connected-parent`); adding a parent from the baby during monitoring (`baby-unit-invite`); the web baby; any change to grace, windows, places, limits or the wire.

## Decisions

### D1 Where the row status is decided

- **(a) Extend `HubLinkState` in the core** with `Allowed { until }` and `PlacesFull`, and report a probe as `Released`. Pros: safety-adjacent logic stays once in the core (AGENTS.md §5.1); the web client could reuse it; testable at the core seam the P0 rule asks for. Cons: API snapshots and the TS types change.
- **(b) Derive it in `BabyModel`** from `Recovering`/`Released` plus the time of the Allow tap. Pros: no binding change. Cons: a platform timer mirrors the core window (the class of bug §5.1 names); the probe cannot be told apart.
- **Recommendation: (a).**

### D2 Status values

`Connected`, `Recovering` (row: "Reconnecting by itself."), `Released` (row: "Not connected." + Allow; also during a probe), `Allowed { until_ms }` (row: "Can connect for 2 minutes. Open GuardedSleep on {name}."), `PlacesFull` (a saved, not trusted, not released link while both places are held: row "Not connected. Two devices are connected; only two can be at once."). `Waiting`, `PeerStopped`, `Failed`, `NeedsPairAgain` keep today's rows. A tombstone and a pending invite link are already filtered out of `links`.

### D3 Allow is today's rejoin

"Allow" on any released row calls the existing baby-side `reopen_join` (owner O2/D2(b)): every released link opens for 2 minutes and the tap does not count towards `MAX_PARENT_REJOINS`. No per-device rejoin.

### D4 Names line

`BabyModel` keeps the names of trusted links in connect order (first `ParentConnected` of the session first) and drops a name when its link is released, forgotten or stopped. `BabyMonitorState.parentName` is replaced by `connectedNames: List<String>`; the over-lock-screen path keeps using the count only (`monitor-over-lock-screen`). "Not my device" keeps its current target until step 2 replaces it.

### D5 Entry label

The coordinator's entry is labelled "Manage parent devices"; owner O1 chose "Parent devices" / "Elterngeräte". This change renames the key's English and German values; other locales follow the catalogue rules.

### D6 Parent hint

The hint is one more line in the existing 5-minute prompt card and troubleshooter, non-critical copy; no new notification and no timer (the prompt's clock already exists).

### Privacy and layers

No new data leaves a device; names stay local and never reach the lock screen; no wire or relay change; no new dependency. Core: D1/D2. Bindings: generated types and `api.txt`. Platform: mapping and names list. UI: rows, connected line, button removed. Copy only in `locales/*.json` (row sentences non-critical).

## Risks / Trade-offs

- `PlacesFull` per link needs a small amount of hub state (the last refusal for that link, cleared when a place frees). Risk: a stale row after both places free; covered by a core test.
- Stacking on an unmerged light-track branch: if it changes, this change rebases on it (AGENTS.md §10.3).

## Discarded alternatives

- **Per-device rejoin** (open only the tapped device): owner chose today's rejoin for all released links (concept D2(a) discarded) to keep the core unchanged.
- **Keep the join button next to the list:** two ways to the same action, one of them a silent no-op (B1, B10).
- **Show "not connected since 22:00" per row:** owner answer to question 1, sentence only.
- **Platform-side status (D1 b):** violates §5.1 and cannot tell a probe from Allow.
