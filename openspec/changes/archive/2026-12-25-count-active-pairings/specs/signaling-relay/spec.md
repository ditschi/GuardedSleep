# signaling-relay (delta)

## ADDED Requirements

### Requirement: Daily count of active pairings

When counting is on, the relay SHALL count each pairing at most once per UTC day, at the moment a join leaves the pairing's own room with a baby device and a parent device in it at the same time. A baby device with two parent devices has two pairings and therefore two rooms. It SHALL NOT count a room with only one role. The count SHALL use only what the relay sees for signaling; devices SHALL send nothing for it.

#### Scenario: Same pairing connects five times

- **WHEN** the same pairing connects 5 times on one UTC day
- **THEN** it is counted as 1

#### Scenario: Baby with two parent devices

- **WHEN** a baby device and its 2 parent devices connect on one UTC day
- **THEN** 2 active pairings are counted

#### Scenario: Baby waits alone

- **WHEN** a baby device waits in its room and no parent device joins
- **THEN** 0 active pairings are counted

#### Scenario: Session over midnight

- **WHEN** a pairing connects at 22:00 UTC and stays connected until 06:00 UTC without a reconnect
- **THEN** it is counted as 1 on the day it started and as 0 on the next day

### Requirement: Only the daily total leaves memory

At its first tick after the UTC day changes, the server SHALL write one log line with the date and the number of active pairings and SHALL then delete every id held for the count. It SHALL NOT write room ids, IP addresses or any other identifier for the count to a log, a disk or another host, and SHALL NOT save the count across a restart.

#### Scenario: Line at midnight

- **WHEN** 37 pairings were active on 10 January 2027 and the clock reaches 00:00 UTC
- **THEN** the log contains the line `2027-01-10 active_pairings=37` and the relay holds no id of that day for the count

#### Scenario: No identifier in the logs (failure)

- **WHEN** a test client with a known room id and a known IP address is counted and the day changes
- **THEN** all server logs contain 0 hits for the room id and 0 hits for the IP address

### Requirement: Incomplete days are marked

The count line of a day that was not counted in full SHALL carry the marker `incomplete`. A day is not counted in full when counting started after the day began, when the server's clock did not move from the previous day directly into it, or when a pairing was left out because the limit of the count was reached.

#### Scenario: Restart in the afternoon (failure)

- **WHEN** 20 pairings were counted, the server restarts at 15:00 UTC and 12 pairings connect after it
- **THEN** the line of that day reads `active_pairings=12 incomplete` after the date

### Requirement: The count is limited per day

The relay SHALL hold at most 100,000 ids for the count of one UTC day. Once it holds that many, it SHALL leave further pairings of that day out of the count and SHALL mark the day as incomplete. Reaching the limit SHALL NOT change how the relay admits devices or forwards messages.

#### Scenario: Made-up rooms reach the limit (attack)

- **WHEN** someone opens more than 100,000 made-up rooms, each with both roles, on one UTC day that was counted from its start
- **THEN** the relay holds 100,000 ids for the count, the line of that day reads `active_pairings=100000 incomplete` after the date, and pairing and monitoring go on as before

### Requirement: Counting is off by default

The server SHALL count active pairings only when its operator switched the count on. Without the switch it SHALL hold no id for a count and SHALL write no count line.

#### Scenario: Own server without the setting

- **WHEN** an own server runs without the setting and pairings connect over a change of the UTC day
- **THEN** nothing is counted and the log contains no count line

#### Scenario: Project server with the switch

- **WHEN** the project server runs with the switch on over a change of the UTC day
- **THEN** the log contains exactly one count line for the ended day
