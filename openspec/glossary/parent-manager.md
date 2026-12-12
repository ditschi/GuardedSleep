# Acceptance glossary: parent-manager

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term                 | DSL                     | Meaning                                                    |
| -------------------- | ----------------------- | ---------------------------------------------------------- |
| open Manage places   | `opensManagePlaces`     | The manager opens "Manage places"; the baby unit is asked. |
| remove a place       | `removesPlace`          | The manager confirms the removal of one place of the list. |
| OK on removal notice | `okaysTheRemovalNotice` | The user taps OK on "A parent device was removed".         |

## Observations

| Term              | DSL                   | Meaning                                                     |
| ----------------- | --------------------- | ----------------------------------------------------------- |
| manage entry      | `seesManageEntry`     | The monitor offers, hides or hints an update for the entry. |
| places listed     | `seesPlaces`          | The list names this many saved parent devices.              |
| removal notice    | `seesRemovalNotice`   | The monitor shows the notice for this many changes.         |
| no removal notice | `seesNoRemovalNotice` | No removal notice is showing.                               |
