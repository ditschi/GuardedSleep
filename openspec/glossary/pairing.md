# Acceptance glossary: pairing

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`; they also serve the `device-setup` scenarios about adding a device.

## Actions

| Term                 | DSL                                 | Meaning                                                                          |
| -------------------- | ----------------------------------- | -------------------------------------------------------------------------------- |
| set up new device    | `setsUpNewDevice`                   | The device asks to set up a new connection; the baby device shows an invite.     |
| scan the invite      | `scansTheInviteOf`                  | The parent device scans the invite the baby device shows; pairing gets time.     |
| night passes         | `timePassesPastMidnight`            | Time passes until one hour after the next local midnight.                        |
| quiet mode on        | `hasQuietModeOn`                    | The baby phone has silenced itself with its quiet-mode rule.                     |
| forget connection    | `forgetsSavedConnection`            | The user forgets the saved connection at a position of the device's list.        |
| name connections     | `hasSavedConnectionsNamed`          | The saved connections carry these names, in list order.                          |
| forget by name       | `forgetsSavedConnectionNamed`       | The user forgets the saved connection with this name.                            |
| connect without scan | `connectsWithoutScan`               | The named saved connection starts monitoring with no scan and no invite.         |
| rename at position   | `renamesSavedConnectionAt`          | The user renames the saved connection at a position of the list.                 |
| try to forget all    | `triesToForgetEverySavedConnection` | The user taps the trash of every saved connection; the device does what it may.  |
| choose role, cancel  | `choosesTheRoleAndCancels`          | The user taps the large role choice and cancels the scan or invite at once.      |
| choose default role  | `choosesDefaultRole`                | The user makes a role the default role of the device.                            |
| mark automatic       | `marksAsAutomaticConnection`        | The user marks a saved connection as the one that starts automatically.          |
| manager on           | `turnsOnManagerFor`                 | The user switches "May manage this baby device" on for the named parent device.  |
| manager off          | `turnsOffManagerFor`                | The user switches "May manage this baby device" off for the named parent device. |

## Observations

| Term                 | DSL                                                      | Meaning                                                                                               |
| -------------------- | -------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| connected names      | `seesConnectedParentNames`                               | The unlocked baby unit names every connected parent device, in the order they connected.              |
| nobody connected     | `seesNoConnectedParentDevice`                            | The unlocked baby unit names no parent device ("No parent device is connected").                      |
| saved connections    | `seesSavedConnections`                                   | The device lists exactly this many saved connections.                                                 |
| saved pairings kept  | `seesSavedPairingsKept`                                  | Each saved connection of before still has its PSK and pin.                                            |
| invite shown         | `seesInvite`                                             | The device shows an invite for another device.                                                        |
| no invite shown      | `seesNoInvite`                                           | The device shows no invite.                                                                           |
| last used today      | `recordsTodayAsLastUsed`                                 | The saved pairing records today's local day as its last used day.                                     |
| quiet mode restored  | `seesQuietModeRestored`                                  | The phone's quiet mode is back to what it was before the app.                                         |
| quiet mode still on  | `seesQuietModeStillOn`                                   | The phone's quiet mode is still the app's.                                                            |
| connection named at  | `seesSavedConnectionNamedAt`                             | The saved connection at a position of the list carries this name.                                     |
| connections named    | `seesSavedConnectionsNamed`                              | The saved connections carry exactly these names, in list order.                                       |
| role choice          | `seesTheRoleChoice`                                      | No role is stored and no default role is set: the app shows the two large choices.                    |
| default role         | `seesDefaultRole`                                        | The default role of the device is this role.                                                          |
| opened as            | `seesItOpenedAs`                                         | The app opened or resumed in this role without asking.                                                |
| automatic connection | `seesAutomaticConnection`                                | This saved connection is the automatic one, or none is.                                               |
| records on disk      | `hasStoredPairings`                                      | The device keeps exactly this many sealed pairing records.                                            |
| keys deleted         | `hasDeletedKeysOfSlots`                                  | Exactly the Keystore keys of these saved slots are deleted.                                           |
| never connected      | `staysNotConnectedFor`                                   | The device never shows "Connected" while the time passes.                                             |
| legacy pairing file  | `hasALegacyPairingFile`                                  | The device still keeps the old single `pairing.bin` record.                                           |
| interrupted writes   | `hasInterruptedWrites`                                   | A `.tmp` sibling sits next to every record file.                                                      |
| unreadable record    | `hasARecordThatCannotBeRead`                             | A saved parent device's record cannot be decrypted.                                                   |
| undeletable file     | `hasAFileThatCannotBeDeleted`                            | A saved baby device's record file cannot be deleted.                                                  |
| forget all           | `forgetsAllConnections`                                  | The device forgets every saved connection of both roles.                                              |
| forget all done      | `seesForgetAllSucceeded`                                 | The forget all reported success.                                                                      |
| forget all failed    | `seesForgetAllFailed`                                    | The forget all reported failure.                                                                      |
| no files left        | `seesNoPairingFilesLeft`                                 | No pairing record, `.tmp` or legacy file remains.                                                     |
| record files         | `seesPairingRecordFiles`                                 | Exactly this many record files remain.                                                                |
| all keys deleted     | `seesAllKeysDeleted`                                     | Every Keystore alias of the pairing slots is gone.                                                    |
| TURN entry           | `hasATurnServer`                                         | The device has a saved TURN server.                                                                   |
| TURN kept            | `keepsItsTurnServer`                                     | The saved TURN server is still there.                                                                 |
| device name set      | `hasDeviceNameSetTo`                                     | The device name in Settings is this text (empty means none).                                          |
| connected            | `seesConnected`                                          | The device shows the link as connected (first verification done).                                     |
| forget, then die     | `forgetsSavedConnectionNamedAndDiesAfterTheForgetMarker` | The user forgets the connection; the process dies right after the forget marker, before the deletion. |
| new pairing in slot  | `getsANewPairingInTheSlotOf`                             | The slot of the named connection holds a new pairing with another pairing id.                         |
| forget marker        | `hasAForgetMarker`                                       | A forget marker ("forgetting <pairing id>") is on disk.                                               |
| no forget marker     | `hasNoForgetMarker`                                      | No forget marker is on disk.                                                                          |
| saved secrets now    | `savedSecretsNow`                                        | The PSK and pin of each saved connection now, to compare later.                                       |
| manager label shown  | `seesManagerLabelOn`                                     | The named saved parent device carries the manager label.                                              |
| manager label absent | `seesNoManagerLabelOn`                                   | The named saved parent device carries no manager label.                                               |
