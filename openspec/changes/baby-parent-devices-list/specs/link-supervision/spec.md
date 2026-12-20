# Spec Delta

## ADDED Requirements

### Requirement: Parent device status on the baby unit

The baby hub SHALL report one status for every saved parent device: connected; reconnecting by itself (a trusted link inside its parent grace period, or the last trusted parent while it is down); not connected (released); allowed (released and inside a rejoin window); or not connected because both places are held. A probe of a released link SHALL NOT change its status. A change of status SHALL make no sound.

#### Scenario: Both parents connected

- **WHEN** Mum's phone and Dad's phone are connected at 20:00 and Grandma's tablet is saved but not connected
- **THEN** the rows read "Mum's phone · Connected now." and "Dad's phone · Connected now.", and Grandma's row reads "Not connected. Two devices are connected; only two can be at once." without a button

#### Scenario: Dad drops past his grace period

- **WHEN** Dad's phone loses the network at 22:00 while Mum's phone stays connected
- **THEN** Dad's row reads "Reconnecting by itself." without a button at 22:03, and "Not connected." with "Allow" from 22:05

#### Scenario: Last parent away

- **WHEN** Mum's phone is the only connected parent and loses the network at 23:00
- **THEN** her row reads "Reconnecting by itself." for as long as she is away and never "Not connected."

#### Scenario: Probe is not allowed (failure guard)

- **WHEN** Dad's link was released at 22:05 and the probe opens it from 22:05:00 to 22:06:00 and again at 22:15
- **THEN** during both, Dad's row stays "Not connected." with "Allow"

#### Scenario: Waiting in the join window

- **WHEN** it is 19:01, inside the join window, and Grandma's tablet has not connected yet
- **THEN** her row reads "Waiting for this device." without a button

#### Scenario: Stopped on the parent device

- **WHEN** Mum's phone is the only parent and stops monitoring at 23:00
- **THEN** her row reads "Monitoring has stopped on this device." without a button

#### Scenario: Needs pairing again

- **WHEN** Dad's phone can no longer show its pin
- **THEN** his row reads "Not connected. Pair this device again." without a button

#### Scenario: Lasting failure has no Allow (failure guard)

- **WHEN** Dad's link is in a lasting failure that needs the user
- **THEN** his row reads "Not connected." without "Allow"

#### Scenario: No status outside monitoring

- **WHEN** the baby device is not monitoring
- **THEN** the parent device list on Home shows no status line

### Requirement: Parent devices list on the baby unit

The Android baby unit SHALL show the status of each saved parent device as one sentence per row of its Parent devices list, with "Allow" only on a released row while both places are not held, and no "Allow" on any other row; the rows keep their rename, forget and manager controls. The list SHALL NOT show a tombstone or an invite in progress.

#### Scenario: Removed and pending devices stay off the list

- **WHEN** the baby unit holds a tombstone of a removed parent device and an invite is in progress
- **THEN** the Parent devices list shows a row for neither

### Requirement: Allow from the baby unit

"Allow" on a released row of the unlocked baby unit SHALL open the rejoin for every released parent link for 2 minutes, SHALL show each of their rows as allowed until the window ends, and SHALL NOT count towards the parent rejoin limit. The Parent devices list SHALL offer no control that disconnects a connected parent device.

#### Scenario: Dad is allowed back

- **WHEN** Dad's link was released at 22:05, someone taps "Allow" on his row at 22:10 and Dad opens the app on his phone at 22:11
- **THEN** his row reads "Can connect for 2 minutes. Open GuardedSleep on Dad's phone." from 22:10, and "Connected now." once Dad's phone connects at 22:11

#### Scenario: Allowed window ends unused

- **WHEN** someone taps "Allow" on Dad's row at 22:10 and Dad's phone does not connect
- **THEN** at 22:12 his row reads "Not connected." with "Allow" again, and nothing sounds

#### Scenario: Allow opens every released device

- **WHEN** Dad's and Grandma's links are both released and someone taps "Allow" on Dad's row at 22:10
- **THEN** both rows read "Can connect for 2 minutes …" until 22:12

#### Scenario: Nothing to tap that disconnects (failure guard)

- **WHEN** Mum's phone and Dad's phone are connected and Grandma's tablet is not
- **THEN** Grandma's row has no "Allow" and no control in the list disconnects Mum or Dad

#### Scenario: Allow on the baby unit is not a parent rejoin

- **WHEN** parent devices already used all 6 rejoins of the night and someone taps "Allow" on the unlocked baby unit
- **THEN** the rejoin window opens, and the 6 parent rejoins are still used up
