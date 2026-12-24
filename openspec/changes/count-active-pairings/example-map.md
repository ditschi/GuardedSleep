# Example map

Confirmed by the owner on 2026-12-24, except the last rule.

**Active pairing:** a pairing whose room became complete on that UTC day, that is, a device joined and then the baby device and the parent device were in it at the same time. A session that only continues over midnight does not count again. A baby with two parent devices has two pairings. The number of families is only an estimate from it.

## Rule: A pairing counts at most once per UTC day, once its baby and parent device are in the room together

### Examples

- confirmed: the same pairing connects 5 times on one UTC day → counted as 1
- confirmed: a baby device with 2 parent devices, both connect → counted as 2
- confirmed: a baby device waits alone in the room, no parent device comes → counted as 0
- confirmed: one session from 22:00 to 06:00 UTC without a reconnect → 1 on the day it started, 0 on the next day

### Questions

- [x] What is counted, families or pairings? Active pairings; "families" is only an estimate.

### Seam

Rust unit test in `guardedsleep-relay` with an injected clock and day. It does not show how often real phones reconnect.

## Rule: Only the date, the number and the marker `incomplete` leave the server's memory

### Examples

- confirmed: 37 pairings on 10 January 2027 → at 00:00 UTC the log line `2027-01-10 active_pairings=37`, then all ids held for the count are deleted
- confirmed (failure): a test with a known room id and a known IP address → 0 hits for either in all logs

### Questions

- [x] Who sees the number? Only the owner, in the server log. It is not published; if it ever is, a value under 10 is shown as "<10".
- [x] Where is it kept? In the rotating Docker log (3 × 10 MB). No database, no volume.

### Seam

Rust tests in `guardedsleep-relay` (day change with an injected day) and `guardedsleep-server` (log output). They do not catch what a reverse proxy or the hoster logs.

## Rule: A day that was not counted from its start is marked as incomplete

### Examples

- confirmed (failure): 20 pairings counted, the server restarts at 15:00 UTC, then 12 pairings connect → `active_pairings=12 incomplete`

### Questions

- [x] Is the count saved across a restart? No, saving it would put ids on the disk.

### Seam

Rust unit test in `guardedsleep-relay` with an injected day.

## Rule: Counting is off unless the operator switches it on

### Examples

- confirmed: an own server without the setting → no counting and no log line
- confirmed: the project server with the switch on → one log line per day

### Questions

- [x] Does this need the user's opt-in? No. The devices send nothing new and the server keeps no identifier; the texts change before the switch is turned on.

### Seam

Rust tests in `guardedsleep-server` (configuration and log output with an injected day).

## Rule: The count holds at most 100,000 pairings a day in memory

### Examples

- proposed (attack): someone opens more than 100,000 made-up rooms in one day → the server holds 100,000 ids, counts no further and writes `active_pairings=100000 incomplete`; pairing and monitoring go on as before

### Questions

- [ ] Found while writing the design: without a limit, made-up rooms fill the server's memory until midnight. Is 100,000 a day with the marker `incomplete` right? Recommended: yes (about 10 MB, far above the expected use).

### Seam

Rust unit test in `guardedsleep-relay` with a small limit. It does not show that a number below the limit is free of made-up rooms.
