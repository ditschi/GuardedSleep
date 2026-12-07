# Example map

<!-- Owner, 2026-12-06: prefers "child" over "baby"; confirmed the planner's split (child for the person, baby device for the role, code unchanged). -->

## Rule: Copy calls the person "the child" and the device "baby device".

### Examples

- confirmed: "Child named as child" — `native.ui.setup.parentSinglePointOfFailure` reads "Alerts for this child arrive only on this device. Keep it charged, nearby and with the sound on." (was "this baby").
- confirmed: "Device keeps its role name" — the role screen shows "Baby device"; the notification reads "Connected to the baby device".
- confirmed: "Baby outside the role name fails" (failure) — an English value "Your baby is making sounds" stops `just gen` with the key and the word.
- confirmed: "Code keeps the role name" — role identifiers, test ids such as `role_baby` and protocol fields are not renamed.
- proposed: "Detected sounds" — the copy keeps "hears a sound" for a detected sound, because the device cannot tell whether the child made it (planner, 2026-12-06; alternative: "Your child is making sounds", which can be wrong for a door or a dog).

### Questions

### Seam

Rust unit test in `crates/i18n-gen` on the catalogue check; the en catalogue itself as fixture.
