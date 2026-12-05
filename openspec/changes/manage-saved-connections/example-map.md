# Example map

Session (the review additions of 2026-12-02 were confirmed by the owner the same day): owner field test feedback 2026-11-28/29; decisions of 2026-11-29 (cap 5 per role, D1, D3, equal-size confirmations), 2026-12-01 (count line only when full, label without dialog) and 2026-12-02 (all merged-concept proposals confirmed; split into this change and `baby-hub-five-parents`; a parent device is forgotten on the baby device only while it is not connected) and 2026-12-05 (icons in the row, default names, "Name of this device", button labels, web client; the examples marked "owner, 2026-12-05" below) and 2026-12-03 (owner sign-off on the round-2 points: "Not monitored" in Settings, the baby-side dialog saying the parent is not told, a stale forget dialog forgets nothing, the orange state opens the troubleshooter). Owner answers of 2026-12-06 (Settings › Connections removed, nothing manages a non-active connection at night, the baby name outside the MAC, both messages carry the name) are marked "confirmed (owner, 2026-12-06)". Owner answers of 2026-12-05 (M1 to M8: Settings is read-only, rename of the connection in use from the monitor's More sheet, the name step and the setting on both roles, the baby sends its device name, defaults) are marked "confirmed (owner, 2026-12-05)". The baby role's examples with 5 saved parent devices and two connected moved to `baby-hub-five-parents`.

## Rule: A parent device keeps up to 5 saved baby devices; a new pairing never replaces one

### Examples

- confirmed: a parent device with 2 saved baby devices taps "Connect to a new baby device" → the scan screen opens and a third baby device is saved next to the first two.
- confirmed: a parent device with 5 saved baby devices taps "Connect to a new baby device" → no scan screen; the cap sheet opens (rule "The add button never disappears").
- confirmed (failure): a baby device with 2 saved parent devices (its cap in this change) is asked to add a parent device → it shows no code and keeps both pairings until one is forgotten.

### Questions

- [x] Does the cap of 5 apply to the baby role too? Yes (owner, 2026-11-29), delivered by `baby-hub-five-parents` (split, owner 2026-12-02); here the baby stays at 2.

### Seam

Kotlin acceptance DSL over TestPhones (pairing store slots, add flow on both roles).

## Rule: Every saved connection can be managed from its row

Revised 2026-12-05 (owner E1, E2, 28.1): the first version's ⋮ sheet (Rename, Connect automatically, Forget, Close) is replaced by icons in the row; see design "Discarded alternatives".

### Examples

- confirmed (owner, 2026-12-05): Home, parent role, 3 saved → each row shows the name, a "Last used" line, a Start pill, a pencil, a trash and a ⋮ button, each 48 dp; nothing is hidden in a menu except "Connect automatically".
- confirmed (owner, 2026-12-05): tapping the pencil on "Grandma's" opens a rename dialog with the name; saving "Grandma's house" shows the new name in the row; nothing starts.
- confirmed (owner, 2026-12-05): tapping the trash on "Grandma's" opens the forget confirmation; it never forgets on that tap.
- confirmed (owner, 2026-12-05): the ⋮ on a parent row opens a menu with only "Connect automatically"; the baby device's rows have no ⋮.
- confirmed: tapping the row itself (not a button) starts "Grandma's" as today.
- confirmed (owner, 2026-12-06, Q1): there is no Settings › Connections page. The Home list ends with the lost-device hint and "Forget all connections"; Home rows show the last-used line and, while monitoring, "In use now" or "Not monitored". Rename and forget do not belong in Settings.
- confirmed (owner, 2026-12-05, M2): while monitoring, the monitor's More sheet has "Rename this connection" for the connection in use only (a session action); no forget is offered anywhere in the monitor.
- confirmed (owner, 2026-12-05, M2): on the baby device a parent is renamed in its unlocked parent list (`baby-hub-five-parents`); the kiosk screen gets no menu.
- proposed (design review, owner to confirm): at 360 dp width and 200 % font scale the name wraps, the buttons sit in a strip below the text, and nothing is clipped.
- proposed (design review, owner to confirm): the pencil and trash have the TalkBack labels "Rename Grandma's" and "Forget Grandma's".
- proposed (design review, owner to confirm): the rename dialog refuses an empty name and a name longer than 30 characters, and has "Cancel" and "Save" at equal size.

### Questions

- [x] Detail page per connection? No (merged concept, owner 2026-12-02).
- [x] Swipe or long press? No (merged concept; accessibility and accidental use).
- [x] Rename and forget in a ⋮ menu or sheet? No: visible icons in the row (owner, 2026-12-05).
- [x] What stays in the ⋮? Only "Connect automatically", parent only (owner, 28.1, 2026-12-05).
- [x] Keep the ⋮ menu with one item, or a direct star toggle for "Connect automatically"? The ⋮ stays (owner, 2026-12-05, M1).
- [x] Does Settings › Connections keep the pencil and trash in its rows? No page at all (owner, 2026-12-06, Q1; the read-only variant of 2026-12-05 is dropped).
- [x] Is the read-only Settings › Connections page still needed? No (owner, 2026-12-06, Q1): removed; the labels live on Home rows, the hint and "Forget all" at the end of the Home list.

### Seam

Kotlin acceptance DSL over TestPhones (UI journey: rename and forget from the row) with stable testTags; web: Vitest and Playwright on the same ids.

## Rule: A new connection gets a stored default name and can be named when pairing ends

### Examples

- confirmed (owner, 2026-12-05): a parent device pairs its first baby device that sent no name → the connection is saved as "Baby device"; a second → "Baby device 2". The name is stored, not derived from the list position.
- confirmed (owner, 2026-12-05, M6): the default name of a new baby connection on the parent is the name the baby device sends ("Nursery"); if it sent none, the first free "Baby device" or "Baby device 2"; a name already in use falls back to the numbered default.
- confirmed (owner, 2026-12-05): at the end of pairing the parent device offers to rename the new connection; the same default is offered on the baby device.
- confirmed (owner, 2026-12-05): "Baby device" is forgotten and "Baby device 2" remains; a new pairing is named "Baby device" (the first free name), not "Baby device 3".
- confirmed (owner, 2026-12-05): the end of pairing shows "Name this device" with the stored name in the field and [Done]; leaving the screen without Done keeps the default and loses nothing.
- confirmed (owner, 2026-12-05): the baby device saves a parent that sent "Dad's phone" as "Dad's phone"; a parent that sent no name as "Parent device", the next as "Parent device 2"; a parent whose name is already used gets the numbered default.

### Questions

- [x] Are default names derived from the list index? No: stored at pairing (owner, 2026-12-05).
- [x] Is the name step shown on the baby device too, before kiosk lock? Yes (owner, 2026-12-05, M3).

### Seam

Kotlin acceptance DSL over TestPhones (sealed record round trip, names after forgetting) plus a UI journey for the name step.

## Rule: The device name the peer sees is the user's choice, on both roles

### Examples

- confirmed (owner, 2026-12-05): a phone never sends its model name (`Build.MODEL`) as device name.
- confirmed (owner, 2026-12-05, M4, M5): Settings › This device has "Name of this device" on both roles; empty (the default) sends nothing.
- confirmed (owner, 2026-12-05, M5b): the baby device also sends its own device name to the parent, inside the sealed pairing/verification message like the parent name today; empty means no name, never the model name. This is a protocol change: the core is the source of truth, so the conformance vectors are blessed (design §1b, core slice).
- confirmed (owner, 2026-12-05, M5b): a baby device named "Nursery" pairs → the parent device saves it as "Nursery".
- confirmed (owner, 2026-12-05, M5b): a baby device with an empty name, or an old baby device without the field → the parent accepts it and saves "Baby device".
- confirmed (owner, 2026-12-05): the parent sets "Mum" and pairs a new baby device → the baby device saves the parent as "Mum".
- confirmed (owner, 2026-12-05): the parent leaves the name empty → the baby device saves the parent as "Parent device" and the pairing works exactly as before.
- confirmed (owner, 2026-12-05): the parent changes "Mum" to "Anna" after pairing → the baby device still shows "Mum" until its user renames it (the name is sent once, at the first verification); the setting's help text says so.
- confirmed (failure guard, owner 2026-12-03 for names in general): the device name appears in no log, notification, `toString` or message to a relay.

### Questions

- [x] Stop sending the phone model? Yes (owner, 2026-12-05).
- [x] Which label? "Name of this device" (owner, 2026-12-05, M4), which also fits user copy.
- [x] Is the setting shown on the parent role only? No: both roles, and the baby sends its name too (owner, 2026-12-05, M5b).
- [x] Is the baby name bound into the pairing proof MAC? No (owner, 2026-12-06, Q3): display data carried like the parent name.
- [x] Is the baby name sent on every proof or only at the first verification? Both `pin_ack` and `baby_proof` carry it (owner, 2026-12-06, Q4); the platform stores it only at pairing.

### Seam

Kotlin acceptance DSL over TestPhones (parent with a name, parent with none, baby saved names, a baby with a name); a core vector test for the new field; a JVM test that `Build.MODEL` is not read; web: Vitest with the in-memory setting.

## Rule: Names are PII and stay off the lock screen

### Examples

- confirmed (owner, 2026-12-03, `baby-hub-five-parents`; applied here 2026-12-05): a connection name or device name never appears on the lock screen, in a notification, in a log line or in a `toString`.
- confirmed: renaming and forgetting need the unlocked app; the row, dialogs and name step show names only there.
- confirmed (failure guard): the foreground-service notification of "Monitoring Nursery" says nothing about "Nursery".

### Questions

- [x] May a name appear on the lock screen? No (owner, 2026-12-03).

### Seam

Kotlin acceptance DSL over TestPhones (decoded notifications and log capture) plus the existing log canary style of check for `toString`.

## Rule: The add button never disappears; a full role is explained

### Examples

- confirmed: 4 of 5 saved on the parent device → no count line, the button works as today.
- confirmed: 5 of 5 saved → a quiet line "5 of 5 saved" under the list; tapping "Connect to a new baby device" opens the cap sheet "This device already has 5 baby devices. Forget one to add another." with the rows sorted least recently used first, each with its trash (the connection in use shows the locked dialog instead of a confirmation).
- confirmed: forgetting "Travel cot" in the cap sheet → the normal confirmation; afterwards the sheet shows "Connect to a new baby device" enabled; the scan starts only when the user taps it.
- confirmed: a baby device with 2 of 2 saved taps "Set up new connection to parent" → "2 of 2 saved" and the cap sheet for parent devices, whose copy says to show a new code (not to scan).
- confirmed (owner, 2026-12-05): the buttons read "Connect to a new baby device" on the parent device and "Set up new connection to parent" on the baby device.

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

- confirmed (owner, 2026-12-05, M2): parent monitors "Nursery"; the More sheet offers "Rename this connection" (current connection only); renaming keeps monitoring running. No screen offers to rename or forget another connection during the night (Settings has no Connections page).
- confirmed (owner, 2026-12-05, "keep the locked behaviour", M2): parent monitors "Nursery"; its trash on the Home row or in the cap sheet opens "In use now. Stop monitoring to forget it." with [Stop monitoring] and [Close] instead of the forget confirmation; Stop opens the existing equal-size stop confirmation; after stopping, the forget confirmation of "Nursery" opens on Home.
- proposed (design review, owner to confirm): the trash of the connection in use stays enabled and looks like the others; a greyed icon would give no reason.
- confirmed (failure): no action in the locked dialog stops monitoring without the stop confirmation.
- confirmed (owner, 2026-12-06, Q1): Home stays reachable while monitoring; its rows show "In use now" and "Not monitored" and the trash of the connection in use opens the locked dialog.
- confirmed (owner, 2026-12-05, M2): the monitor offers no forget for the active connection anywhere.
- confirmed: "Forget all connections" while monitoring → "Stop monitoring first." and nothing is deleted.

### Questions

- [x] With rename and forget gone from Settings, nothing manages a non-active connection during a night. Yes (owner, 2026-12-06, Q2): the user ends monitoring for that.
- [x] Combined "Stop and remove" on the parent? No: a stop as a side effect of cleanup is the missed-alarm path (merged concept).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: On the baby device, a parent device is forgotten only while the baby device is not monitoring

### Examples

- confirmed: the baby device is not monitoring; trash on parent B → confirmation → B's pairing and key are deleted.
- confirmed: the baby device monitors; after kiosk unlock, the trash on any parent device opens "Stop monitoring to forget a parent device." with [Close] and forgets nothing. Forgetting a parent device that is not connected while monitoring comes with `baby-hub-five-parents` (owner, 2026-12-02).
- confirmed: renaming any parent device is possible at any time after kiosk unlock, in the unlocked parent list (owner, 2026-12-05, M2); no kiosk menu is invented.
- confirmed (failure): the baby device stopped and forgot B; B received the normal stop notice and shows that the baby device stopped. When B starts again later, the baby device never accepts it; B never shows "Connected" and warns quietly (`quiet-until-first-connection`); its troubleshooter lists the step for a forgotten connection. The baby-side forget dialog says that B is not told (round-2 review C1).

### Questions

- [x] Forget a connected parent device in place (with device credential)? No: only while it is not connected (owner, 2026-12-02). This replaces D2.
- [x] Where does forgetting a not-connected parent device while monitoring go? Into `baby-hub-five-parents`, because the running hub holds every saved parent link in memory and needs a core operation to drop one (Technical Review C3; owner, 2026-12-02). Here the baby device forgets only while it is not monitoring.

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forgetting is deliberate and honest about the other device

### Examples

- confirmed: on the parent device, trash → "Forget Grandma's? This device stops using Grandma's. To use it again, scan a new code. The baby device still knows this device: forget it there too." with [Keep] [Forget] side by side, equal size, nothing pre-selected, Forget in the theme error colour.
- confirmed: on the baby device, trash → "Forget Dad's phone? Dad's phone can no longer listen. To use it again, show a new code." with the same buttons.
- confirmed: forgetting the default connection adds "Grandma's won't connect automatically any more."
- confirmed: no undo after Forget.
- confirmed (failure): the forget dialog of "Grandma's" is open, "Grandma's" starts monitoring meanwhile, and Forget is tapped → nothing is forgotten and the locked dialog opens (round-2 review I2).
- confirmed (owner, 2026-12-06, Q1): the end of the Home connection list shows "To stop a lost device from listening, forget it on the baby device."

### Questions

- [x] Equal-size buttons? Yes for the stop confirmation (owner, 2026-11-29); the merged concept applies the same style to forget confirmations (confirmed 2026-12-02).

### Seam

Kotlin acceptance DSL over TestPhones.

## Rule: Forget all removes every connection of this device

### Examples

- confirmed: a device being given away has 2 parent and 3 baby connections → "Forget all connections" at the end of the Home connection list → one confirmation "Forget all connections? This device forgets 3 baby devices and 2 parent devices …" → all 5 records and their Keystore keys are deleted; settings stay.
- confirmed (failure): a record that cannot be read at that moment (Keystore busy) is deleted too, and its key.
- confirmed (failure): when a file or key cannot be deleted, the device says so and does not report success.
- confirmed: no hold-to-confirm; one confirmation with equal-size buttons.

### Questions

- [x] Forget all in alpha? Yes (owner D3, 2026-11-29).

### Seam

Kotlin acceptance DSL over TestPhones (store and Keystore fake).

## Rule: A parent device says which baby devices it does not monitor

### Examples

- confirmed: parent monitors "Nursery" with "Leo's room" also saved → the monitor screen names "Nursery"; the Home row of "Leo's room" shows "Not monitored" (confirmed, owner, 2026-12-06, Q1: the label lives on the Home row; round-2 review I3).
- confirmed: while monitoring "Nursery", also while its link is reconnecting, the Home list shows "Leo's room" with "Not monitored" and "Nursery" with "In use now".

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

- confirmed (owner, 2026-12-06, Q1): while monitoring, "Forget all connections" at the end of the Home list opens the locked "In use now. Stop monitoring to forget all connections." dialog and deletes nothing.
