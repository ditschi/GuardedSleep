# Example map

Session (the review additions of 2026-12-02 were confirmed by the owner the same day): owner field test feedback 2026-11-28/29; decisions of 2026-11-29 (cap 5 per role, D1, D3, equal-size confirmations), 2026-12-01 (count line only when full, label without dialog) and 2026-12-02 (all merged-concept proposals confirmed; split into this change and `baby-hub-five-parents`; a parent device is forgotten on the baby device only while it is not connected) and 2026-12-03 (owner sign-off on the round-2 points: "Not monitored" in Settings, the baby-side dialog saying the parent is not told, a stale forget dialog forgets nothing, the orange state opens the troubleshooter). The baby role's examples with 5 saved parent devices and two connected moved to `baby-hub-five-parents`.

## Rule: A parent device keeps up to 5 saved baby devices; a new pairing never replaces one

### Examples

- confirmed: a parent device with 2 saved baby devices taps "Set up new devices" → the scan screen opens and a third baby device is saved next to the first two.
- confirmed: a parent device with 5 saved baby devices taps "Set up new devices" → no scan screen; the cap sheet opens (rule "The add button never disappears").
- confirmed (failure): a baby device with 2 saved parent devices (its cap in this change) is asked to add a parent device → it shows no code and keeps both pairings until one is forgotten.

### Questions

- [x] Does the cap of 5 apply to the baby role too? Yes (owner, 2026-11-29), delivered by `baby-hub-five-parents` (split, owner 2026-12-02); here the baby stays at 2.

### Seam

Kotlin acceptance DSL over TestPhones (pairing store slots, add flow on both roles).

## Rule: Every saved connection can be managed from its row

### Examples

- confirmed: Home, parent role, 3 saved → each row shows the name, a "Last used" line, a Start pill and a 48 dp ⋮ button; tapping ⋮ on "Grandma's" opens a sheet with Rename, Connect automatically, Forget this baby device…, Close.
- confirmed: tapping the row itself (not ⋮) starts "Grandma's" as today.
- confirmed: Settings › Connections lists the same rows with the same ⋮ sheet.
- confirmed: on the baby role the sheet has Rename and Forget this parent device… (no "Connect automatically").

### Questions

- [x] Detail page per connection? No; one sheet (merged concept, owner 2026-12-02).
- [x] Swipe or long press? No (merged concept; accessibility and accidental use).

### Seam

Kotlin acceptance DSL over TestPhones (UI journey: open sheet, rename, forget) with stable testTags.

## Rule: The add button never disappears; a full role is explained

### Examples

- confirmed: 4 of 5 saved on the parent device → no count line, the button works as today.
- confirmed: 5 of 5 saved → a quiet line "5 of 5 saved" under the list; tapping "Set up new devices" opens the cap sheet "This device already has 5 baby devices. Forget one to add another." with the rows sorted least recently used first and the connection in use without Forget.
- confirmed: forgetting "Travel cot" in the cap sheet → the normal confirmation; afterwards the sheet shows "Set up new devices" enabled; the scan starts only when the user taps it.
- confirmed: a baby device with 2 of 2 saved taps "Add parent device" → "2 of 2 saved" and the cap sheet for parent devices, whose copy says to show a new code (not to scan).

### Questions

- [x] Count line only when full, or from 3 saved on? Only when full (owner, 2026-12-01).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Last used is shown per connection

### Examples

- confirmed: connected today → "Used today"; yesterday → "Used yesterday"; 12 days ago → "Last used 12 days ago"; never → "Never used".
- confirmed: "Last used" is updated when a monitoring session first verifies the link with that device, stored as a day in the sealed record.
- confirmed: a session that started at 22:00 yesterday and still runs at 07:00 today shows "Used today" (the day is also written when the local date changes during a session).
- confirmed (privacy failure guard): the day never appears in a log, a message to the peer or a relay.

### Questions

- [x] Day granularity only, or also the time of day? Day only: less metadata on a lost device (merged concept; confirmed with the proposals, owner 2026-12-02).
- [x] Which day: UTC or local? The local calendar day of this device (review I8, 2026-12-02; a UTC day shows "yesterday" at 00:30).

### Seam

Kotlin acceptance DSL over TestPhones (sealed record round trip, display, date change) plus a redaction test of `toString` and decoded messages.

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

## Rule: On the baby device, a parent device is forgotten only while the baby device is not monitoring

### Examples

- confirmed: the baby device is not monitoring; ⋮ on parent B → Forget → confirmation → B's pairing and key are deleted.
- confirmed: the baby device monitors; after kiosk unlock, ⋮ on any parent device → no Forget; the sheet says "Stop monitoring to forget a parent device." Forgetting a parent device that is not connected while monitoring comes with `baby-hub-five-parents` (owner, 2026-12-02).
- confirmed: renaming any parent device is possible at any time after kiosk unlock.
- confirmed (failure): the baby device stopped and forgot B; B received the normal stop notice and shows that the baby device stopped. When B starts again later, the baby device never accepts it; B never shows "Connected" and warns quietly (`quiet-until-first-connection`); its troubleshooter lists the step for a forgotten connection. The baby-side forget dialog says that B is not told (round-2 review C1).

### Questions

- [x] Forget a connected parent device in place (with device credential)? No: only while it is not connected (owner, 2026-12-02). This replaces D2.
- [x] Where does forgetting a not-connected parent device while monitoring go? Into `baby-hub-five-parents`, because the running hub holds every saved parent link in memory and needs a core operation to drop one (Technical Review C3; owner, 2026-12-02). Here the baby device forgets only while it is not monitoring.

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forgetting is deliberate and honest about the other device

### Examples

- confirmed: on the parent device, ⋮ → "Forget this baby device…" → "Forget Grandma's? This device stops using Grandma's. To use it again, scan a new code. The baby device still knows this device: forget it there too." with [Keep] [Forget] side by side, equal size, nothing pre-selected, Forget in the theme error colour.
- confirmed: on the baby device, ⋮ → "Forget this parent device…" → "Forget Dad's phone? Dad's phone can no longer listen. To use it again, show a new code." with the same buttons.
- confirmed: forgetting the default connection adds "Grandma's won't connect automatically any more."
- confirmed: no undo after Forget.
- confirmed (failure): the forget dialog of "Grandma's" is open, "Grandma's" starts monitoring meanwhile, and Forget is tapped → nothing is forgotten and the sheet shows the locked note (round-2 review I2).
- confirmed: Settings › Connections shows "To stop a lost device from listening, forget it on the baby device."

### Questions

- [x] Equal-size buttons? Yes for the stop confirmation (owner, 2026-11-29); the merged concept applies the same style to forget confirmations (confirmed 2026-12-02).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forget all removes every connection of this device

### Examples

- confirmed: a device being given away has 2 parent and 3 baby connections → "Forget all connections" at the bottom of Settings › Connections → one confirmation "Forget all connections? This device forgets 3 baby devices and 2 parent devices …" → all 5 records and their Keystore keys are deleted; settings stay.
- confirmed (failure): a record that cannot be read at that moment (Keystore busy) is deleted too, and its key.
- confirmed (failure): when a file or key cannot be deleted, the device says so and does not report success.
- confirmed: no hold-to-confirm; one confirmation with equal-size buttons.

### Questions

- [x] Forget all in alpha? Yes (owner D3, 2026-11-29).

### Seam

Kotlin acceptance DSL over TestPhones (store and Keystore fake).

## Rule: A parent device says which baby devices it does not monitor

### Examples

- confirmed: parent monitors "Nursery" with "Leo's room" also saved → the monitor screen names "Nursery"; Settings › Connections shows "Leo's room" with "Not monitored" (Home is not shown while monitoring, so the label lives in Settings; round-2 review I3).
- confirmed: while monitoring "Nursery", also while its link is reconnecting, Settings › Connections shows "Leo's room" with "Not monitored" and "Nursery" with "In use now".

### Questions

- [x] Is a label enough for the alpha? Yes: "Not monitored" on the rows and the monitored name on the monitor screen, no extra dialog (owner, 2026-12-01).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: The troubleshooter explains a peer that forgot this connection

### Examples

- confirmed: the baby device forgot this parent; the parent reaches level 2 with cause `peer_absent` → the troubleshooter lists "If the other device was reset or forgot this connection, forget it here too and set it up again."

### Questions

- [x] Notify the other device automatically? Not in this change; backlog IDEA (sealed forgotten notice).

### Seam

Kotlin acceptance DSL over TestPhones; web: Vitest.
