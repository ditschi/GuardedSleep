# Spec Delta

## ADDED Requirements

### Requirement: Child state lease in the baby hub

The baby hub SHALL hold at most one child state, `visit` or `stay`, keyed by the holder's LinkId. The holder SHALL send a refresh every 20 seconds. The hub SHALL end the state when the holder ends it, when the holder's link has been down 60 seconds (`lost`), or when 90 seconds pass without a refresh while the link is up. On every parent link open it SHALL send the current state or an explicit none. After a restart there SHALL be no state, and the holder SHALL send it again on link-up.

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

#### Scenario: Refreshes stop while the link stays up (failure)

- **WHEN** Anna's link is up and the hub gets no refresh for 90 s
- **THEN** the hub ends the state and Ben's device alerts normally

#### Scenario: The hub restarts (failure)

- **WHEN** the baby device restarts while Anna holds a state
- **THEN** no state exists after the restart, every parent link open gets an explicit none, and Anna's device sends the state again when its link is up

#### Scenario: A second start is refused (failure)

- **WHEN** Ben's device starts a child state while Anna's state is held
- **THEN** the hub keeps Anna's state, answers Ben's start with the result `held`, and Ben's device shows Anna's state

### Requirement: A forgotten child state ends at a ceiling

The hub SHALL end a visit when 32 minutes have passed since the last confirmation, and a stay when 8 hours and 2 minutes have passed since the last confirmation, whatever the holder's refreshes say. A holder that stops monitoring or forgets the pairing SHALL end its state at once. A modified paired client that keeps confirming is an accepted risk.

#### Scenario: No confirmation for 32 minutes (failure)

- **WHEN** a visit started at 03:00 and no confirmation arrived by 03:32 although refreshes continue
- **THEN** the hub ends the visit and the other parent device alerts normally

#### Scenario: No confirmation for 8 hours and 2 minutes (failure)

- **WHEN** a stay started at 23:30 and no confirmation arrived by 07:32 although refreshes continue
- **THEN** the hub ends the stay and the other parent device alerts normally

### Requirement: Child state messages

A child state SHALL travel only as `child_state`, `child_state_result`, `child_state_other` and `child_state_seen`. Each message SHALL be at most 512 bytes, strictly parsed, and at most 1 per second per link; excess is dropped and counted. `child_state` is accepted only from a pinned parent link, the others only from the hub. A hub-only reason from a parent is rejected. An `id` is scoped to the link and hub run.

#### Scenario: A parent sends a hub-only reason (failure)

- **WHEN** a parent link sends `child_state` with the reason `lost`
- **THEN** the hub rejects the message and changes no state

#### Scenario: An oversize or too frequent message is dropped (failure)

- **WHEN** a parent link sends a message of more than 512 bytes, or more than 1 message in a second
- **THEN** the hub drops it and counts it, and no state changes

### Requirement: The other parent's name comes from the hub

A parent SHALL NOT send a name in `child_state`; the strict parser SHALL reject a name field. When the hub relays a state, it SHALL add the holder's stored device name (`name` in `child_state_other`) and SHALL add the other parent's stored name to its answer (`other_name` in `child_state_result`). Both come from the proven hello, cleaned and at most 64 characters. An empty name falls back to "The other parent". A device keeps a name in memory for the state only and never logs it.

#### Scenario: The hub adds the holder's name

- **WHEN** Anna's device named itself "Anna" in its proven hello and starts a visit
- **THEN** Ben's device reads "Anna is with the child until 03:17" and Anna's own message carried no name

#### Scenario: The other parent reads the time of the next question

- **WHEN** Anna's core starts or refreshes a visit, it adds `ask_in_ms` (the time to its next question, at most 30 min) to `child_state`; a stay, an end and a repeat without a visit carry none, and the strict parser rejects the field there and above 30 min
- **THEN** the hub relays it unchanged in `child_state_other`, Ben's core raises `OtherChildState` with `until_in_ms` (the time left when it arrives, so the platform can show "until 03:17"), and an absent field shows no time

#### Scenario: The hub answers with the other parent's name

- **WHEN** Ben's device named itself "Ben" in its hello and Anna starts a state
- **THEN** the answer to Anna carries "Ben", so her device can say "Ben's phone stays quiet." and "Ben's device not reached, it keeps alerting"

#### Scenario: An empty name falls back

- **WHEN** Anna's device sent no name and starts a visit
- **THEN** Ben's device reads "The other parent is with the child until 03:17" and, for a lost holder, "The other parent's phone is not connected. This phone is watching again."

#### Scenario: A long name is cut

- **WHEN** the stored name has 80 characters and the hub relays a state
- **THEN** the relayed name has 64 characters, and a name of 64 characters of 4 bytes each fits in a message of 512 bytes

#### Scenario: A parent sends a name (failure)

- **WHEN** a parent link sends `child_state` with a field `name`
- **THEN** the hub rejects the message, changes no state, and the other parent device never shows that name

### Requirement: The hub reports delivery and never silences blind

The hub SHALL report `delivered` only when another parent answered `child_state_seen` within 5 seconds, and `nobody_else` when no other parent link is connected. If `child_state_seen` is missing after 5 seconds, the hub SHALL send an end to that link and tell the holder "not reached". It SHALL ignore an old `noise_ack`.

#### Scenario: Message does not reach the other device (failure)

- **WHEN** Anna's message does not reach Ben's device at 03:02
- **THEN** Anna's device shows "Ben's device not reached, it keeps alerting", the hub sends an end to Ben's link, and Ben's device alerts on
- **WHEN** the message reaches Ben's device
- **THEN** no line about the other device appears on Anna's device

#### Scenario: A late answer is not delivered (failure)

- **WHEN** Ben's device answers `child_state_seen` at 03:02:04.9, and in another run at 03:02:05.0, after Anna's start at 03:02:00
- **THEN** the first is delivered, and in the second the hub sends an end to Ben's link and tells Anna's device "not reached"

#### Scenario: An old noise acknowledgment is ignored (failure)

- **WHEN** a captured old `noise_ack` arrives
- **THEN** the hub ignores it and changes no state

#### Scenario: Only one parent device connected

- **WHEN** Anna is the only connected parent device and holds "I'm staying with the child"
- **THEN** the card adds "No other device is connected. Nobody else is alerted."

### Requirement: The other parent device follows the relayed state

The other parent device SHALL hold a relayed child state only as long as the hub relays it. The hub SHALL relay each refresh. The device SHALL drop its silence 90 seconds after the last relayed refresh while its link is up, and at once on an explicit none or an end. An app restart on either device SHALL restore no child state; the hub is the only source.

#### Scenario: Relayed refreshes stop (failure)

- **WHEN** Ben's link is up and the last relayed refresh was 90 s ago
- **THEN** Ben's device drops its silence and alerts normally

#### Scenario: A parent joins during a state

- **WHEN** Ben's link opens while Anna holds a state
- **THEN** the hub sends him the state and his device is silent for noise

#### Scenario: An app restart restores no child state (failure)

- **WHEN** Ben's app restarts while Anna holds a state
- **THEN** his device holds no state until the hub sends one on the link open

## MODIFIED Requirements

### Requirement: A removed pairing leaves a tombstone, not a place

When a manager removes a parent that is not connected, the hub SHALL delete that parent's pairing from the saved list, end its child state, and keep a tombstone (`parent-manager`). A tombstone SHALL hold no place, SHALL receive no media, alert or status, and SHALL open only where a saved pairing would: the join window and a rejoin window. A verified attempt on a tombstone SHALL end in the existing refusal phase with the outcome "removed" and then release the link, never in a session.

#### Scenario: Tombstone answers once

- **WHEN** the removed tablet reaches the baby unit in the join window
- **THEN** the hub answers "removed" through the refusal phase, drops the tombstone and releases the link

#### Scenario: No place, no audio (failure guard)

- **WHEN** a tombstone exists and the baby makes noise
- **THEN** the tombstone receives nothing and holds no place

#### Scenario: Removal does not touch running links (failure guard)

- **WHEN** mum removes grandma's tablet while mum and dad are connected
- **THEN** mum's and dad's links, child states and alerts continue without a break
