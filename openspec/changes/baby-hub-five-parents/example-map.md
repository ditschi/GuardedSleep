# Example map

Session: owner decisions of 2026-11-29 (5 saved per role) and 2026-12-02:

- The baby device accepts every saved parent device, at most 2 at a time.
- A further parent device gets a clear message.
- The work is split from `manage-saved-connections`.
- Joining is open to all at the start; afterwards a parent device joins only when a connected parent device or the baby device asks for it.
- A parent device that was connected tonight comes back by itself.
- Touch-wake shows the count, and the names appear after unlock.
- Loud alarms come only after a first connection (`quiet-until-first-connection`).

The round-1 and round-2 reviews of 2026-12-02 fed the remaining examples; the owner confirmed them the same day. Round 3 (2026-12-03) added the examples marked "round 3": the owner decided the first pairing while full, the total outage and the lock-screen text; the others follow from those decisions; the owner signed them off on 2026-12-03.

## Rule: A baby device keeps up to 5 saved parent devices and accepts each of them

### Examples

- confirmed: an old phone as baby device is paired with mum, dad, grandma and grandpa (4 saved) → after pairing a babysitter, 5 are saved and none was replaced.
- confirmed: the child sleeps at grandma's; the baby device starts at 19:00 and only grandma connects at 19:01 → grandma is trusted and hears alerts, without anything chosen on the baby device.
- confirmed (failure): a baby device with 5 saved parent devices is asked to add another → it shows no code and keeps all 5 until one is forgotten.

### Questions

- [x] Are saved parent devices used automatically, or chosen per night? Every saved parent device may connect (owner, 2026-12-02).

### Seam

Core unit tests and the host simulation (`guardedsleep-sim`: hub with 5 saved), plus the Kotlin acceptance DSL for the add flow.

## Rule: Joining is open at the start, afterwards only on request

### Examples

- confirmed: the baby device starts at 19:00; mum connects at 19:00:30 → every saved parent device may join until 19:02:30 (the join window: 2 minutes after the start and 2 minutes after the first trusted parent, whichever is later).
- confirmed: grandma starts at 21:00, long after the window → the baby device does not answer her; her device warns quietly ("Not connected yet", soft reminders, `quiet-until-first-connection`) and raises no alarm.
- confirmed: mum taps "Let another parent device join" at 21:01 → for 2 minutes every parent device that has not joined may connect; grandma connects.
- confirmed: the same via the unlocked baby device.
- confirmed: dad was connected at 19:01, loses the network at 22:00 for 8 minutes and his grace has run out → his link reopens by itself 60 s every 10 minutes and he comes back without anyone tapping anything (owner, 2026-12-02).
- confirmed (failure): with mum connected all night, the baby device never opens the links of grandma, grandpa or the babysitter by itself after the window.
- confirmed (round 3, owner 2026-12-03): mum and dad are connected, grandma never joined but is monitoring, and the baby device's Wi-Fi drops for 1 minute → mum and dad come back; grandma's link stays closed, so she cannot take their place.
- confirmed (round 3): mum and dad were connected since 19:01; the system kills the baby app at 03:00 and it resumes → mum and dad reconnect by themselves; grandma's link is not opened.
- confirmed (round 3): a trusted parent device asks for a rejoin every 2 minutes all night → 6 windows open, later requests from parent devices are ignored; the unlocked baby device can always open one.
- confirmed (round 3): grandma starts at 21:00 after the window and taps "Not connected yet" → the troubleshooter also says to ask a connected parent device, or the baby device, to let her join.
- confirmed (round 4): the baby device is restarted by hand at 22:00, dad joins at once, mum's device is out of range until 22:05 → mum escalates loudly as before, and her alarm's troubleshooter lists the same join hint.

### Questions

- [x] Should the baby device keep searching for parent devices that never joined? No: only at the start and on request (owner, 2026-12-02).
- [x] Should a parent device that was connected tonight come back by itself? Yes (owner, 2026-12-02).
- [x] Who may come back while nobody is connected? Only parent devices that were connected tonight (owner, 2026-12-03).

### Seam

Core unit tests and the host simulation (join window, rejoin, released openings only for links trusted in the session).

## Rule: At most 2 parent devices are connected at the same time

### Examples

- confirmed: 5 parent devices are saved; at 21:00 mum and dad connect in the join window → both are trusted and hear alerts.
- confirmed: mum taps "Let another parent device join" at 21:05 and grandma connects in that window while mum and dad are trusted → within seconds grandma's device shows "Not listening: two other parent devices are using {name}." with OK, plays one notification sound, raises no alarm and does not escalate.
- confirmed: after OK, grandma's device shows Home and is not monitoring.
- confirmed: dad stops at 23:00 → grandma's device stays on Home; it never retries by itself.
- confirmed (failure): grandma's device never shows the monitoring screen or "Connected" while it has no place.
- confirmed: grandma started with the screen off → the notification stays on the lock screen until she taps OK; the notification never names the connection, also when unlocked; the name is on Home after OK (round 3, owner 2026-12-03; round 4: one name-free text).
- confirmed (round 3, failure): the system kills grandma's app while the notice is shown → the app does not resume monitoring by itself.
- confirmed (failure): mum's device was connected at 21:00, the app was killed at 01:00 and resumed by itself, and in the meantime grandma took the free place → mum's device ignores "places full" and escalates as a lost connection (as today), not with the quiet notice.
- confirmed: mum's alarm in that case says "Two other parent devices are using the baby device." as its cause line, without the connection name because the alarm shows over the lock screen (round 4), and without changing the level, sound or escalation.
- confirmed: grandma's notice does not bypass Do Not Disturb, like every warning before a first connection (`quiet-until-first-connection`); the notification stays visible.

### Questions

- [x] What does a further parent device get? A clear message, once with a sound, no alarm (owner, 2026-12-02).
- [x] Does it retry by itself when a place frees up? No (owner, 2026-12-01).
- [x] A parent device that was connected tonight and lost its place? Normal alarm (owner, 2026-12-02), also after a restart (persisted flag).
- [x] The connection name on the lock screen? No, it may be the child's name; it shows after unlock (owner, 2026-12-03).
- [x] Mum's cause line and grandma's notice without DND bypass? Yes, both (owner, 2026-12-02). Wording "two other parent devices are using {name}", true during grace too (owner, 2026-12-02).

### Seam

Core unit tests and the host simulation (hub with 5 saved, 3 starting; resume with the persisted flag), plus the Kotlin acceptance DSL with three parent phones.

## Rule: Who holds a place is decided the same way every time

### Examples

- confirmed: mum and dad are trusted; dad's network drops at 22:00 → dad keeps his place for 5 minutes (grace); grandma in a rejoin window at 22:02 gets "places full"; grandma in a rejoin window at 22:06 connects.
- confirmed: mum and dad both lose the network at 22:00 (nobody trusted) → grandma in a rejoin window at 22:01 connects at once; mum returning at 22:03 takes the second place; dad returning at 22:04 gets "places full" and, because he was connected since his start, escalates as a lost connection.
- confirmed (failure): two parent devices that are both down never block a third while nobody listens.
- confirmed (failure): a parent device paired a minute ago, whose first connection takes the pin, gets no place while two others hold both places.
- confirmed (round 3, owner 2026-12-03): in that case both devices keep the pairing; the new parent device shows "places full" and connects later in an open window without a new code. Accepted: someone who photographed the code learns that two parent devices are listening.

### Questions

- [x] Is the grace rule right? Yes (owner, 2026-12-02).
- [x] First pairing while full: keep the pairing or let the code expire? Keep it (owner, 2026-12-03).

### Seam

Core unit tests and the host simulation.

## Rule: Only the real baby device can say "places full"

### Examples

- confirmed (attack): a device holding an old pairing of the baby device (a sold phone) acts as the baby device and sends "places full" to dad's device → dad's device ignores it and keeps trying.
- confirmed (attack): a device without a valid pairing proof joins the room of a saved pairing while both places are held → it receives no "places full" and learns nothing about how many parent devices are connected.
- confirmed (attack): a relay replays a "places full" from an earlier attempt to dad's device → dad's device ignores it.

### Questions

- [x] Does this need an owner decision? No: it is the security condition of D1 (Security Architect, Technical Architect, 2026-12-02).

### Seam

Core unit tests and the host simulation (attack scenarios), protocol negative vectors.

## Rule: The baby device shows who is listening

### Examples

- confirmed: mum and dad are connected; an adult touches the baby device → the screen says "2 of 2 parent devices connected", without names.
- confirmed (round 3): mum is connected and dad's network dropped 2 minutes ago → the screen says "1 of 2 parent devices connected"; a parent device in its grace period does not count.
- confirmed: after kiosk unlock, the connections list names mum and dad as connected and shows the other saved parent devices with their last-used line.

### Questions

- [x] Names on touch-wake or only after unlock? Count on touch-wake, names after unlock (owner, 2026-12-02).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: While the baby device monitors, a parent device that is not connected can be forgotten

### Examples

- confirmed: the baby device monitors with parent A connected and parent B saved but not connected; after kiosk unlock, ⋮ on B → Forget → confirmation → B's pairing and key are deleted; A keeps listening without interruption.
- confirmed: ⋮ on A while A is connected → no Forget; the sheet says "Connected now. You can forget it when it is not connected."
- confirmed (failure): after B was forgotten while the baby device monitors, the baby device never accepts B again, not on LAN either; B escalates only if it had been connected since its start, otherwise it warns quietly.

### Questions

- [x] Forget a connected parent in place? No: only parent devices that are not connected (owner, 2026-12-02).
- [x] In which change? Here, because it needs a hub operation (owner, 2026-12-02).

### Seam

Core unit tests and the host simulation (forget a released, waiting or recovering link while another is trusted), plus the Kotlin acceptance DSL.
