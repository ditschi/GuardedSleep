# Acceptance glossary: pairing

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`; they also serve the `device-setup` scenarios about adding a device.

## Actions

| Term                 | DSL                           | Meaning                                                                      |
| -------------------- | ----------------------------- | ---------------------------------------------------------------------------- |
| set up new device    | `setsUpNewDevice`             | The device asks to set up a new connection; the baby device shows an invite. |
| scan the invite      | `scansTheInviteOf`            | The parent device scans the invite the baby device shows; pairing gets time. |
| night passes         | `timePassesPastMidnight`      | Time passes until one hour after the next local midnight.                    |
| quiet mode on        | `hasQuietModeOn`              | The baby phone has silenced itself with its quiet-mode rule.                 |
| forget connection    | `forgetsSavedConnection`      | The user forgets the saved connection at a position of the device's list.    |
| name connections     | `hasSavedConnectionsNamed`    | The saved connections carry these names, in list order.                      |
| forget by name       | `forgetsSavedConnectionNamed` | The user forgets the saved connection with this name.                        |
| connect without scan | `connectsWithoutScan`         | The named saved connection starts monitoring with no scan and no invite.     |

## Observations

| Term                | DSL                      | Meaning                                                           |
| ------------------- | ------------------------ | ----------------------------------------------------------------- |
| saved connections   | `seesSavedConnections`   | The device lists exactly this many saved connections.             |
| invite shown        | `seesInvite`             | The device shows an invite for another device.                    |
| no invite shown     | `seesNoInvite`           | The device shows no invite.                                       |
| last used today     | `recordsTodayAsLastUsed` | The saved pairing records today's local day as its last used day. |
| quiet mode restored | `seesQuietModeRestored`  | The phone's quiet mode is back to what it was before the app.     |
| quiet mode still on | `seesQuietModeStillOn`   | The phone's quiet mode is still the app's.                        |
