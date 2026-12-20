# Spec Delta

## ADDED Requirements

### Requirement: Child state lease in the baby hub

The baby hub SHALL hold at most one child state, `visit` or `stay`, for one parent link, the holder, with a lease. It SHALL relay the state to every other connected parent link and replay it to one that joins later. It SHALL end the state when the holder ends it, when the lease runs out, or when the holder's link has been disconnected for more than 60 s, and tell the others the reason. A state from another parent SHALL replace it.

#### Scenario: Holder's connection lost during a visit (failure)

- **WHEN** Anna is with the child, her device loses the connection at 03:08 and is not back by 03:09, more than 60 s, without an active ending
- **THEN** Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally from then

#### Scenario: Holder's connection lost while staying (failure)

- **WHEN** Anna is staying with the child and her battery dies at 04:10, and there is no connection by 04:11, more than 60 s
- **THEN** Ben's device vibrates, shows "Anna's phone is not connected. This phone is watching again." and alerts normally

#### Scenario: Active ending

- **WHEN** Anna taps "No longer with the child" at 03:10
- **THEN** the state ends on both devices, and Ben's device changes its line only, with no vibration

#### Scenario: Stopping the monitoring while staying (failure)

- **WHEN** Anna stops the monitoring on her device while she stays with the child
- **THEN** the confirmation says "Ben's device alerts again", and Ben's device alerts normally for noise afterwards, without an alert at that moment

### Requirement: Child state messages

The parent and the baby SHALL exchange a child state only as `child_state`, `child_state_result`, `child_state_other` and `child_state_seen`, on a trusted, pinned link, strictly parsed and size-bounded, with no device name. The hub SHALL report `delivered` only when another parent answered `child_state_seen` within 5 s, and `nobody_else` when no other parent link is connected.

#### Scenario: Message does not reach the other device (failure)

- **WHEN** Anna's message does not reach Ben's device at 03:02
- **THEN** Anna's device shows "Ben's device not reached, it keeps alerting", and Ben's device alerts on
- **WHEN** the message reaches Ben's device
- **THEN** no line about Ben appears on Anna's device

#### Scenario: Only one parent device connected

- **WHEN** Anna is the only connected parent device and holds "I'm staying with the child"
- **THEN** the card adds "No other device is connected. Nobody else is alerted."

## MODIFIED Requirements

### Requirement: A removed pairing leaves a tombstone, not a place

When a manager removes a parent that is not connected, the hub SHALL delete that parent's pairing from the saved list, end any pause that parent set, and keep a tombstone (`parent-manager`). A tombstone SHALL hold no place, SHALL receive no media, alert or status, and SHALL open only where a saved pairing would: the join window and a rejoin window. A verified attempt on a tombstone SHALL end in the existing refusal phase with the outcome "removed" and then release the link, never in a session.

#### Scenario: Tombstone answers once

- **WHEN** the removed tablet reaches the baby unit in the join window
- **THEN** the hub answers "removed" through the refusal phase, drops the tombstone and releases the link

#### Scenario: No place, no audio (failure guard)

- **WHEN** a tombstone exists and the baby makes noise
- **THEN** the tombstone receives nothing and holds no place

#### Scenario: Removal does not touch running links (failure guard)

- **WHEN** mum removes grandma's tablet while mum and dad are connected
- **THEN** mum's and dad's links, child states and alerts continue without a break
