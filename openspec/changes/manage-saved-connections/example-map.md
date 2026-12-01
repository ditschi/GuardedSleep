# Example map

Session: owner field test feedback 2026-11-28/29 and the decisions of 2026-11-29 (cap 5 in both roles, D1, D2, D3, equal-size confirmations). Proposals come from the merged UX concept (three designers + UX expert).

## Rule: Each role keeps up to 5 saved connections

### Examples

- confirmed: a parent device with 2 saved baby devices taps "Set up new devices" → the scan screen opens and a third baby device can be saved.
- confirmed: a baby device with 4 saved parent devices taps "Add parent device" → it shows a new code; after pairing, 5 parent devices are saved and none of the 4 is replaced.
- confirmed: a parent device with 5 saved baby devices taps "Set up new devices" → no scan screen; the cap sheet opens (rule "Cap reached is explained").
- confirmed (failure): a baby device that pairs a new parent device never overwrites an existing parent pairing; with no free place it pairs only after one was forgotten.

### Questions

- [x] Does the cap of 5 apply to the baby role too? Yes (owner, 2026-11-29).

### Seam

Kotlin acceptance DSL over TestPhones (pairing store slots, add flow on both roles).

## Rule: At most 2 parent devices are connected to a baby device at the same time

### Examples

- confirmed: 5 parent devices are saved on the baby device; at 21:00 parent A and parent B connect → both are trusted and hear alerts.
- confirmed: parent C starts at 21:05 while A and B are trusted → C shows "Not listening: two other parent devices are listening to {name}." with OK, no connection alarm and no escalation.
- proposed: after OK, C returns to Home (monitoring stopped on C).
- proposed: B stops at 23:00 → C, if started again, connects (a place is free).
- confirmed (failure): C never shows the normal monitoring screen or "Connected" while it is not trusted.
- proposed (attack): a device without a valid pairing proof never receives the busy reply; it learns nothing about how many parents are connected.

### Questions

- [x] What does a third parent device get? The first two win; the third gets a calm busy screen (owner D1, 2026-11-29).
- [ ] Should C retry by itself when a place becomes free (e.g. every 2 minutes for 10 minutes), or only when the user starts again?

### Seam

Core unit tests and the host simulation (`guardedsleep-sim`: hub with 5 saved, 3 starting), plus the Kotlin acceptance DSL for the busy screen.

## Rule: Every saved connection can be managed from its row

### Examples

- proposed: Home, parent role, 3 saved → each row shows the name, a "Last used" line, a Start pill and a 48 dp ⋮ button; tapping ⋮ on "Grandma's" opens a sheet with Rename, Connect automatically, Forget this baby device…, Close.
- proposed: tapping the row itself (not ⋮) starts "Grandma's" as today.
- proposed: Settings › Connections lists the same rows with the same ⋮ sheet.
- proposed: on the baby role the sheet has Rename and Forget this parent device… (no "Connect automatically").

### Questions

- [x] Detail page per connection? No; one sheet (merged concept).
- [x] Swipe or long press? No (merged concept; accessibility and accidental use).

### Seam

Kotlin acceptance DSL over TestPhones (UI journey: open sheet, rename, forget) with stable testTags.

## Rule: The add button never disappears; a full role is explained

### Examples

- proposed: 4 of 5 saved → no count line, the button works as today.
- proposed: 5 of 5 saved → a quiet line "5 of 5 saved" under the list; tapping "Set up new devices" opens the cap sheet "This device already has 5 baby devices. Forget one to add another." with the rows sorted least recently used first and the connection in use without Forget.
- proposed: forgetting "Travel cot" in the cap sheet → the normal confirmation; afterwards the sheet shows "Set up new devices" enabled; the scan starts only when the user taps it.

### Questions

- [ ] Count line only when full (proposed), or from 3 saved on?

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Last used is shown per connection

### Examples

- proposed: connected today → "Used today"; yesterday → "Used yesterday"; 12 days ago → "Last used 12 days ago"; never → "Never used".
- proposed: "Last used" is updated when a monitoring session first verifies the link with that device, stored as a day number in the sealed record.
- proposed (privacy failure guard): the day never appears in a log, a message to the peer or a relay; the log canary passes.

### Questions

- [ ] Day granularity only (proposed), or also the time of day?

### Seam

Kotlin acceptance DSL over TestPhones (sealed record round trip, display) plus the log canary.

## Rule: Managing never endangers a running night

### Examples

- proposed: parent monitors "Nursery"; ⋮ on "Grandma's" → Rename and Forget work; monitoring of "Nursery" continues without interruption.
- proposed: parent monitors "Nursery"; ⋮ on "Nursery" → "In use now. Stop monitoring to forget it." with [Stop monitoring]; Stop opens the existing equal-size stop confirmation; after stopping, the same sheet reopens on Home.
- proposed (failure): no action in the sheet stops monitoring without the stop confirmation.
- proposed: Settings › Connections stays reachable while monitoring (today hidden).
- proposed: "Forget all connections" while monitoring → "Stop monitoring first." and nothing is deleted.

### Questions

- [x] Combined "Stop and remove" on the parent? No: a stop as a side effect of cleanup is the missed-alarm path (merged concept).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: A baby device can cut off a parent device while it monitors

### Examples

- proposed: baby monitors with A and B trusted; after kiosk unlock, ⋮ on B → Forget → confirmation "Forget B? A keeps listening." → B's link closes, B's pairing and key are deleted, A is unaffected.
- proposed: baby monitors with only A trusted; ⋮ on A → Forget → confirmation with "Keep monitoring" and "Stop and forget", equal size → Stop and forget stops monitoring and deletes A.
- proposed (failure): after B was forgotten on the baby, B's next attempts fail the pairing proof; B escalates as a lost connection and shows the troubleshooter.
- proposed: renaming is possible at any time after kiosk unlock.

### Questions

- [ ] D2 said "stop first for alpha, in place together with the hub". The hub is alpha scope, so in-place forget is proposed for alpha. Confirm?

### Seam

Core unit tests and the host simulation (hub release-and-delete with two trusted links), plus the Kotlin acceptance DSL.

## Rule: Forgetting is deliberate and honest about the other device

### Examples

- proposed: ⋮ → "Forget this baby device…" → confirmation "Forget Grandma's? This device stops using Grandma's. To use it again, scan a new code. The baby device still knows this device: forget it there too." with [Keep] [Forget] side by side, equal size, nothing pre-selected, Forget in the theme error colour.
- proposed: forgetting the default connection adds "Grandma's won't connect automatically any more."
- proposed: no undo after Forget.
- proposed: Settings › Connections shows "To stop a lost device from listening, forget it on the baby device."

### Questions

- [x] Equal-size buttons? Yes for the stop confirmation (owner, 2026-11-29); the merged concept applies the same style to forget confirmations.

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forget all removes every connection of this device

### Examples

- confirmed: a device being given away has 2 parent and 3 baby connections → "Forget all connections" at the bottom of Settings › Connections → one confirmation "Forget all connections? This device forgets 3 baby devices and 2 parent devices …" → all 5 records and their Keystore keys are deleted; settings stay.
- proposed (failure): a record that cannot be read at that moment (Keystore busy) is deleted too, and its key.
- proposed: no hold-to-confirm; one confirmation with equal-size buttons.

### Questions

- [x] Forget all in alpha? Yes (owner D3, 2026-11-29).

### Seam

Kotlin acceptance DSL over TestPhones (store and Keystore fake).

## Rule: A parent device says which baby devices it does not monitor

### Examples

- proposed: parent monitors "Nursery" with "Leo's room" also saved → Home's row of "Leo's room" shows "Not monitored" while "Nursery" runs; the monitor screen names "Nursery".
- proposed (failure): the baby device "Leo's room" running on its own is never shown as monitored on this parent device.

### Questions

- [ ] Is a label enough for the alpha, or should starting the second baby device warn on the parent ("This device monitors Nursery only")?

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: The troubleshooter explains a peer that forgot this connection

### Examples

- proposed: the baby device forgot this parent; the parent reaches level 2 with cause `peer_absent` → the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Questions

- [x] Notify the other device automatically? Not in this change; backlog IDEA (sealed forgotten notice).

### Seam

Kotlin acceptance DSL over TestPhones; web: Vitest.
