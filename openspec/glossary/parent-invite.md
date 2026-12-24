# Acceptance glossary: parent-invite

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term                  | DSL                      | Meaning                                                            |
| --------------------- | ------------------------ | ------------------------------------------------------------------ |
| invite a parent       | `asksToInviteAParent`    | The manager asks for an invite; the platform checks the lock then. |
| cancel the invite     | `cancelsTheInvite`       | Cancel, or the screen leaves the front: the invite ends.           |
| answer the invitation | `answersTheInvite`       | The manager adds or declines the device that wants to join.        |
| add a parent device   | `asksToAddAParentDevice` | The unlocked baby unit opens an invite itself.                     |
| answer at the baby    | `answersAsTheBabyUnit`   | The baby unit adds or declines the device that scanned its code.   |

## Observations

| Term             | DSL                  | Meaning                                                            |
| ---------------- | -------------------- | ------------------------------------------------------------------ |
| invite entry     | `seesInviteEntry`    | The monitor offers, hides or explains the entry (lock, update).    |
| invite code      | `seesInviteCode`     | A code to scan is showing.                                         |
| no invite screen | `seesNoInviteScreen` | No invite screen, code or question is showing.                     |
| join question    | `seesJoinQuestion`   | The device asks whether this named device may join, with its code. |
| invite refusal   | `seesInviteRefusal`  | The inviter reads this refusal in plain words.                     |
| add code         | `seesAddCode`        | The baby unit shows a code to scan for a new parent device.        |
| add question     | `seesAddQuestion`    | The baby unit asks whether this named device may join, with code.  |
| add refusal      | `seesAddRefusal`     | The baby unit tells the person in front of it this refusal.        |
