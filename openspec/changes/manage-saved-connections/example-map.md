# Example map

Session (all examples confirmed by the owner on 2026-12-02, after the review of the proposals): owner field test feedback 2026-11-28/29 and the decisions of 2026-11-29 (cap 5 in both roles, D1, D2, D3, equal-size confirmations). Proposals come from the merged UX concept (three designers + UX expert).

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
- confirmed: after OK, C returns to Home (monitoring stopped on C).
- confirmed: B stops at 23:00 → C stays on Home; when the user starts C again, it connects (a place is free). C never retries by itself.
- confirmed (failure): C never shows the normal monitoring screen or "Connected" while it is not trusted.
- confirmed (attack): a device without a valid pairing proof never receives the busy reply; it learns nothing about how many parents are connected.

### Questions

- [x] What does a third parent device get? The first two win; the third gets a calm busy screen (owner D1, 2026-11-29).
- [x] Should C retry by itself when a place becomes free? No, only when the user starts again (owner, 2026-12-01).

### Seam

Core unit tests and the host simulation (`guardedsleep-sim`: hub with 5 saved, 3 starting), plus the Kotlin acceptance DSL for the busy screen.

## Rule: Every saved connection can be managed from its row

### Examples

- confirmed: Home, parent role, 3 saved → each row shows the name, a "Last used" line, a Start pill and a 48 dp ⋮ button; tapping ⋮ on "Grandma's" opens a sheet with Rename, Connect automatically, Forget this baby device…, Close.
- confirmed: tapping the row itself (not ⋮) starts "Grandma's" as today.
- confirmed: Settings › Connections lists the same rows with the same ⋮ sheet.
- confirmed: on the baby role the sheet has Rename and Forget this parent device… (no "Connect automatically").

### Questions

- [x] Detail page per connection? No; one sheet (merged concept).
- [x] Swipe or long press? No (merged concept; accessibility and accidental use).

### Seam

Kotlin acceptance DSL over TestPhones (UI journey: open sheet, rename, forget) with stable testTags.

## Rule: The add button never disappears; a full role is explained

### Examples

- confirmed: 4 of 5 saved → no count line, the button works as today.
- confirmed: 5 of 5 saved → a quiet line "5 of 5 saved" under the list; tapping "Set up new devices" opens the cap sheet "This device already has 5 baby devices. Forget one to add another." with the rows sorted least recently used first and the connection in use without Forget.
- confirmed: forgetting "Travel cot" in the cap sheet → the normal confirmation; afterwards the sheet shows "Set up new devices" enabled; the scan starts only when the user taps it.

### Questions

- [x] Count line only when full, or from 3 saved on? Only when full (owner, 2026-12-01).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Last used is shown per connection

### Examples

- confirmed: connected today → "Used today"; yesterday → "Used yesterday"; 12 days ago → "Last used 12 days ago"; never → "Never used".
- confirmed: "Last used" is updated when a monitoring session first verifies the link with that device, stored as a day number in the sealed record.
- confirmed (privacy failure guard): the day never appears in a log, a message to the peer or a relay; the log canary passes.

### Questions

- [x] Day granularity only, or also the time of day? Day only: less metadata on a lost device (merged concept; planner decision 2026-12-01, the owner may revise it in review).

### Seam

Kotlin acceptance DSL over TestPhones (sealed record round trip, display) plus the log canary.

## Rule: Managing never endangers a running night

### Examples

- confirmed: parent monitors "Nursery"; ⋮ on "Grandma's" → Rename and Forget work; monitoring of "Nursery" continues without interruption.
- confirmed: parent monitors "Nursery"; ⋮ on "Nursery" → "In use now. Stop monitoring to forget it." with [Stop monitoring]; Stop opens the existing equal-size stop confirmation; after stopping, the same sheet reopens on Home.
- confirmed (failure): no action in the sheet stops monitoring without the stop confirmation.
- confirmed: Settings › Connections stays reachable while monitoring (today hidden).
- confirmed: "Forget all connections" while monitoring → "Stop monitoring first." and nothing is deleted.

### Questions

- [x] Combined "Stop and remove" on the parent? No: a stop as a side effect of cleanup is the missed-alarm path (merged concept).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: A baby device can cut off a parent device while it monitors

### Examples

- confirmed: baby monitors with A and B trusted; after kiosk unlock, ⋮ on B → Forget → confirmation "Forget B? A keeps listening." → B's link closes, B's pairing and key are deleted, A is unaffected.
- confirmed: baby monitors with only A trusted; ⋮ on A → Forget → confirmation with "Keep monitoring" and "Stop and forget", equal size → Stop and forget stops monitoring and deletes A.
- confirmed (failure): after B was forgotten on the baby, the baby device never accepts B's next attempts (it no longer holds B's pairing); B escalates as a lost connection and shows the troubleshooter.
- confirmed: renaming is possible at any time after kiosk unlock.

### Questions

- [x] In-place forget of a connected parent device in the alpha? Yes (owner, 2026-12-01; the hub is alpha scope).

### Seam

Core unit tests and the host simulation (hub release-and-delete with two trusted links), plus the Kotlin acceptance DSL.

## Rule: Forgetting is deliberate and honest about the other device

### Examples

- confirmed: ⋮ → "Forget this baby device…" → confirmation "Forget Grandma's? This device stops using Grandma's. To use it again, scan a new code. The baby device still knows this device: forget it there too." with [Keep] [Forget] side by side, equal size, nothing pre-selected, Forget in the theme error colour.
- confirmed: forgetting the default connection adds "Grandma's won't connect automatically any more."
- confirmed: no undo after Forget.
- confirmed: Settings › Connections shows "To stop a lost device from listening, forget it on the baby device."

### Questions

- [x] Equal-size buttons? Yes for the stop confirmation (owner, 2026-11-29); the merged concept applies the same style to forget confirmations.

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forget all removes every connection of this device

### Examples

- confirmed: a device being given away has 2 parent and 3 baby connections → "Forget all connections" at the bottom of Settings › Connections → one confirmation "Forget all connections? This device forgets 3 baby devices and 2 parent devices …" → all 5 records and their Keystore keys are deleted; settings stay.
- confirmed (failure): a record that cannot be read at that moment (Keystore busy) is deleted too, and its key.
- confirmed: no hold-to-confirm; one confirmation with equal-size buttons.

### Questions

- [x] Forget all in alpha? Yes (owner D3, 2026-11-29).

### Seam

Kotlin acceptance DSL over TestPhones (store and Keystore fake).

## Rule: A parent device says which baby devices it does not monitor

### Examples

- confirmed: parent monitors "Nursery" with "Leo's room" also saved → Home's row of "Leo's room" shows "Not monitored" while "Nursery" runs; the monitor screen names "Nursery".
- confirmed (failure): the baby device "Leo's room" running on its own is never shown as monitored on this parent device.

### Questions

- [x] Is a label enough for the alpha? Yes: "Not monitored" on the row and the monitored name on the monitor screen, no extra dialog (owner, 2026-12-01).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: The troubleshooter explains a peer that forgot this connection

### Examples

- confirmed: the baby device forgot this parent; the parent reaches level 2 with cause `peer_absent` → the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Questions

- [x] Notify the other device automatically? Not in this change; backlog IDEA (sealed forgotten notice).

### Seam

Kotlin acceptance DSL over TestPhones; web: Vitest.
