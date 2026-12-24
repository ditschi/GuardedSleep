# Design

## Context

The relay is sans-IO and knows only a monotonic clock (`Millis`). It already decides when a room is complete (`Room::is_complete`: protocol v3, one baby, one parent) to issue TURN credentials. The room id is stable per pairing, so the same pairing can be recognised on the same day. The server ticks the relay every 500 ms and, in production, logs no relay events.

## Goals / Non-Goals

**Goals:** one honest number per day for the owner; no identifier outside memory; nothing to maintain (no storage, no dashboard, no dependency).

**Non-Goals:** households, retention, session length, app or web statistics, history across container replacement.

## Decisions

### D1 Where the count lives

- **Counter in `guardedsleep-relay` (recommended).** Pros: the room id never leaves the crate that owns it; testable without sockets or clocks. Cons: the crate gets one more concern (one small module, `daily.rs`).
- **The relay reports each complete room to the server, which counts.** Pros: relay stays smaller. Cons: the room id crosses into the layer that writes logs, which `RelayEffect` and `LogEvent` avoid on purpose today.

Decision: counter in the relay. It inserts the room id into a set in `seat()` after `add_member`, if the room is complete. Rooms of protocol v2 are not counted; their ids are not derived from a pairing.

### D2 How the relay learns the UTC day

The platform owns the clock. The server computes the day number (`unix seconds / 86400`) and calls `Relay::roll_day(day) -> Option<DayTotal>` before each `on_tick`. `DayTotal { day, count, incomplete }` holds no id. The first call turns counting on; the Android LAN listener never calls it, so no binding changes and the phone counts nothing.

- The day in which the first call happens is incomplete.
- Any change of the day number ends the day. The new day is complete only if it is the direct successor, so a suspended host or a corrected clock never yields a day that looks complete but is not. A clock that is set back can write the same date twice; the later line then carries `incomplete`.
- A join in the up to 500 ms between midnight and the next tick counts for the old day. Accepted.
- The line and the deletion happen at the first tick after midnight. If the host is suspended over midnight, the ids stay in memory until it wakes up. Accepted.

### D3 Output

`stderr`, one line without prefix, independent of `GS_LOG_EVENTS`: `2027-01-10 active_pairings=37` or `… active_pairings=12 incomplete`. A graceful stop writes nothing.

The date needs a day number → `YYYY-MM-DD` conversion.

- **Own function of about ten lines (recommended).** Pros: no dependency; tested against fixed dates (1970-01-01, 2000-02-29, 2027-01-10, 2100-03-01). Cons: own calendar code.
- **`time` or `jiff`.** Pros: maintained. Cons: a new runtime dependency for one format; neither is in `Cargo.lock`.
- **Log the day number.** Cons: not readable for the owner and not the confirmed line.

### D4 Switch

`GS_COUNT_PAIRINGS` (clap flag `--count-pairings`, the same form as `GS_LOG_EVENTS`), default off. `docker/public-server/compose.yaml` passes `"${GS_COUNT_PAIRINGS:-0}"`, so self-hosters who copy the stack stay uncounted. An older image ignores the variable silently, so the server prints `pairing count: on` at the start, as it does for TURN. Local PC mode (`--local`) uses the same relay and would count too if someone set the switch there; accepted, because it is off by default.

### D5 Limit against made-up rooms

Anyone can open rooms with invented ids (the relay cannot verify a pairing). The existing limits allow 10 new rooms a minute per address (one IPv4 address or one IPv6 /64), so one address can add about 14,400 a day. Whoever holds an IPv6 /56 has 256 such addresses and reaches 100,000 in about 40 minutes. The marker `incomplete` can therefore be forced cheaply; pairing and monitoring do not suffer.

- **Fixed limit of 100,000 ids a day, then `incomplete` (recommended, waits for the owner's answer in the example map).** Pros: memory stays near 10 MB. Cons: one more rule.
- **No limit.** Pros: simplest. Cons: many addresses can grow the memory until midnight; the server also carries pairing and recovery.

The limit protects the server, not the number: the number can be inflated and is an indication, not a proof.

### D6 Privacy position

- The devices send nothing new; "Relay-visible data" in `signaling-mailboxes` does not change.
- New: the room id of an ended session stays in memory until the first tick after 00:00 UTC (at most about 24 hours, longer only if the host is suspended) instead of being dropped with the room. Whoever can read the server's memory could see which rooms were active that day. No address or time is kept with it.
- Position: a daily server total without identifiers is not app telemetry in the sense of AGENTS §7.5, so there is no opt-in; §7.5 gets one narrow sentence: "A server-side daily total from data the server already receives, off by default and without a stored identifier, is not telemetry." The privacy policy must still say it, because "We do NOT collect analytics or usage data" would no longer be exact. This is not legal advice; the open controller question in the privacy policy stays with the owner.

### D7 Order

Texts first, then the switch. The code ships switched off, so merging it changes no promise. The owner updates the published German policy and switches the project server on at the start of the closed test.

## Review

Security/Privacy and Critical Reviewer, one round (2026-12-24): no `CRITICAL`, five `IMPORTANT`, all accepted: the test seam is named (tasks 2.1, 2.2), `incomplete` covers clock jumps (spec), the definition matches the confirmed midnight example (example map), a server release is a task (4.2), and the missing texts are listed (3.1, 3.3, 3.4).

## Discarded alternatives

- **Opt-in report from the app** (`IDEA` in the backlog): needs an endpoint, consent copy in 20 languages and a Play data form entry; a daily total answers today's question.
- **Linking pairings to households** (`REJECTED`): needs a graph of devices or addresses, exactly the profile the product promises not to build.
- **Analytics service, self-hosted or not** (Plausible, Matomo, Firebase): needs client events and an operator-side store.
- **Deriving the number from TURN or proxy logs:** the public deployment keeps no such logs by design.
- **Keyed hashes instead of room ids in memory:** the key sits in the same memory and room ids are random, so it protects little and adds a concept.
- **Probabilistic counter (HyperLogLog):** keeps no id list, but the number becomes inexact at the small values expected and it needs a dependency or own code. Revisit if the server ever counts far more.
- **Saving the count across restarts:** would put ids on the disk.
- **Metrics endpoint (Prometheus):** a new listener and an operator stack for one number a day.

## Risks / Trade-offs

- **The history is short-lived.** Replacing the container (every image update) deletes its Docker log. The owner saves the lines first; the README gets the command. A lost history is acceptable, a volume is not needed.
- **Undercount.** Devices close their internet mailboxes once connected, so a pairing that monitors for days without a reconnect counts only on the first day. Pairings that use only the same Wi-Fi or an own server never count.
- **Small numbers.** During the closed test a value such as 1 can point to a person the owner knows. Only the owner sees it.
- **Promise drift.** If the switch is turned on before the texts are live, the policy is wrong; the README names the order.
