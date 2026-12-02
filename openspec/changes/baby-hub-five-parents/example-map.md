# Example map

Session: owner decisions of 2026-11-29 (5 saved per role) and 2026-12-02 (the baby device accepts every saved parent device, at most 2 at a time; a further parent device gets a clear "already two connected" message; split from `manage-saved-connections`). Proposals come from the round-1 reviews of 2026-12-02 (Critical Reviewer, Security Architect, Technical Architect) and wait for the owner.

## Rule: A baby device keeps up to 5 saved parent devices and accepts each of them

### Examples

- confirmed: an old phone as baby device is paired with mum, dad, grandma and grandpa (4 saved) → after pairing a babysitter, 5 are saved and none was replaced.
- confirmed: the child sleeps at grandma's; the baby device monitors and only grandma connects → grandma is trusted and hears alerts, without anything chosen on the baby device.
- confirmed (failure): a baby device with 5 saved parent devices is asked to add another → it shows no code and keeps all 5 until one is forgotten.

### Questions

- [x] Are saved parent devices used automatically, or chosen per night? Every saved parent device may connect while the baby device monitors (owner, 2026-12-02).

### Seam

Core unit tests and the host simulation (`guardedsleep-sim`: hub with 5 saved), plus the Kotlin acceptance DSL for the add flow.

## Rule: At most 2 parent devices are connected at the same time

### Examples

- confirmed: 5 parent devices are saved; at 21:00 mum and dad connect → both are trusted and hear alerts.
- confirmed: grandma starts at 21:05 while mum and dad are trusted → within seconds grandma's device shows "Not listening: two other parent devices are connected to {name}." with OK, plays one notification sound, raises no alarm and does not escalate.
- confirmed: after OK, grandma's device shows Home and is not monitoring.
- confirmed: dad stops at 23:00 → grandma's device stays on Home; when grandma starts again, she connects. It never retries by itself.
- confirmed (failure): grandma's device never shows the monitoring screen or "Connected" while it has no place.
- proposed: grandma started with the screen off → the notification stays on the lock screen until she taps OK.
- proposed: mum's device was connected at 21:00, lost the network at 22:00 for 7 minutes, and grandma took the free place at 22:06 → when mum's device returns, it escalates as a lost connection (as today), not with the quiet notice.

### Questions

- [x] What does a further parent device get? A clear message "two other parent devices are connected", once with a sound, no alarm (owner, 2026-12-02).
- [x] Does it retry by itself when a place frees up? No (owner, 2026-12-01).
- [ ] A parent device that was already connected tonight and lost its place: normal alarm (proposed, so the parent on duty is never silenced), or the same quiet notice?

### Seam

Core unit tests and the host simulation (hub with 5 saved, 3 starting), plus the Kotlin acceptance DSL with three parent phones for the notice.

## Rule: Who holds a place is decided the same way every time

### Examples

- proposed: mum and dad are trusted; dad's network drops at 22:00 → dad keeps his place for 5 minutes (grace); grandma starting at 22:02 gets "places full"; grandma starting again at 22:06 connects.
- proposed: mum and dad both lose the network at 22:00 (nobody trusted) → grandma starting at 22:01 connects at once; when mum returns at 22:03, she connects too (second place); dad returning at 22:04 gets "places full".
- proposed (failure): two parent devices that are both down never block a third while nobody listens.

### Questions

- [ ] Is the grace rule above right: a dropped parent keeps its place for 5 minutes only while the other place is connected, and when nobody is connected the first parent device to connect wins?

### Seam

Core unit tests and the host simulation.

## Rule: Only the real baby device can say "places full"

### Examples

- proposed (attack): a device holding an old pairing of the baby device (a sold phone) acts as the baby device and sends "places full" to dad's device → dad's device ignores it and keeps trying to connect (and escalates as usual if the real baby device does not answer).
- proposed (attack): a device without a valid pairing proof joins the room of a saved pairing while both places are held → it receives no "places full" and learns nothing about how many parent devices are connected.

### Questions

- [x] Does this need an owner decision? No: it is the security condition of D1 (Security Architect, Technical Architect, 2026-12-02); listed here for the owner's information.

### Seam

Core unit tests and the host simulation (attack scenarios), protocol negative vectors.

## Rule: A further parent device gets its answer before its first alarm stage

### Examples

- confirmed: while mum and dad hold both places, the baby device opens the links of the other saved parent devices every 2 minutes for 60 seconds → grandma's device, started at any time, gets "places full" within about 2 minutes.
- proposed: while fewer than 2 places are held, the cadence is as before (60 seconds every 10 minutes after the join window).
- proposed: until the answer arrives, grandma's device shows the normal neutral "Connecting…"; it would warn only after about 20 seconds as today, so the answer can come after that first quiet hint.

### Questions

- [ ] Grandma's device may show the first quiet "still connecting" hint (about 20 seconds) before the answer arrives after up to 2 minutes; it never reaches the alarm. Acceptable?

### Seam

Core unit tests and the host simulation (timing of openings and the parent's escalation clock).

## Rule: The baby device says who is listening

### Examples

- proposed: mum and dad are connected; an adult touches the baby device → the screen says "2 of 2 parent devices connected: Mum's phone, Dad's phone".
- proposed: after kiosk unlock, the connections list marks mum and dad as connected and the other saved parent devices with their last-used line.

### Questions

- [ ] Show the local names of the connected parent devices on the touch-wake screen (proposed, so a stale or lost phone that took a place is noticed), or only the count?

### Seam

Kotlin acceptance DSL over TestPhones.
