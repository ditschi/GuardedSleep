# Spec Delta

## ADDED Requirements

### Requirement: Add time on the parent device row

For 24 hours after a parent device was added during monitoring, its row in the baby unit's parent device list SHALL show "Added today at <time>" in place of the last-used line, after midnight "Added yesterday at <time>", and after the 24 hours the usual last-used line. The line is display only; no rule depends on it.

#### Scenario: Added tonight

- **WHEN** grandma's tablet was added at 19:31
- **THEN** her row shows "Added today at 19:31" at 19:32, "Added yesterday at 19:31" at 02:00 and at 19:30 the next day, and the usual last-used line at 19:32 the next day

## MODIFIED Requirements

### Requirement: Parent devices list on the baby unit

The Android baby unit SHALL show the status of each saved parent device as one sentence per row of its Parent devices list, with "Allow" only on a released row while both places are not held, and no "Allow" on any other row; the rows keep their rename, forget and manager controls. The list SHALL NOT show a row for a tombstone or for the pending device of an invite in progress; while the baby unit's own invite is open, its code or confirmation (`parent-invite`) is shown in place of the list.

#### Scenario: Removed and pending devices stay off the list

- **WHEN** the baby unit holds a tombstone of a removed parent device and an invite is in progress
- **THEN** the Parent devices list shows a row for neither, also after the invite screen closed without "Add"
