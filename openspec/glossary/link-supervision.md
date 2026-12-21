# Acceptance glossary: link-supervision

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term               | DSL                  | Meaning                                                                        |
| ------------------ | -------------------- | ------------------------------------------------------------------------------ |
| acknowledge        | `acknowledgesAlarm`  | The parent acknowledges the link-lost alarm ("I'm checking").                  |
| allow              | `allowsParentDevice` | The unlocked baby unit taps "Allow" on a parent device row (needs the button). |
| network down       | `networkDown`        | One device loses its network; every live connection fails and none is made.    |
| network up         | `networkUp`          | The device's network is back; the cores' next attempts connect.                |
| network drop       | `losesNetwork`       | The device's network is off for a duration (time passes), then back.           |
| sealed write fails | `sealedWriteFails`   | The device's sealed pairing record cannot be written from now on.              |

## Observations

| Term                 | DSL                           | Meaning                                                                                  |
| -------------------- | ----------------------------- | ---------------------------------------------------------------------------------------- |
| link phase           | `sees`                        | The device shows the given link phase (connecting, reconnecting, connected, ...).        |
| link phase, later    | `eventuallySees`              | The device shows the given phase within a time limit.                                    |
| stays away           | `staysAwayFor`                | Time passes and the device shows no connected link at any moment of it.                  |
| link level           | `seesLevel`                   | The device shows the given escalation level (0 to 3).                                    |
| link level at least  | `seesLevelAtLeast`            | The device shows the given escalation level or a higher one.                             |
| link-lost alarm      | `hasLinkLostAlarm`            | The parent raised the link-lost alarm.                                                   |
| no alarm             | `hasNoAlarm`                  | The parent raised no link-lost alarm.                                                    |
| link restored        | `seesLinkRestored`            | The parent shows that the link is back and how long it was down.                         |
| network signals      | `seesNetworkAvailableSignals` | The device's platform reported a restored network this many times.                       |
| new attempt          | `startsNewAttemptWithin`      | A new attempt starts within a duration of the network coming back.                       |
| one connection       | `hasOneConnectionPerAttempt`  | No attempt of the device is left open next to the live one.                              |
| missed events        | `seesMissedEventsNotice`      | The parent shows the missed-events notice after an outage.                               |
| pairing verified     | `seesPairingVerified`         | The device has a verified link to its paired peer.                                       |
| failure or warning   | `seesWarning`                 | The device shows a terminal failure or a security warning.                               |
| peer stopped         | `seesPeerStopped`             | The device shows that the peer stopped on purpose, not that the link was lost.           |
| sealed write tries   | `hasTriedTheSealedWrite`      | The device tried the failing sealed write this often, all within a time span.            |
| rejoin request       | `letsAnotherParentJoin`       | A connected parent, or the unlocked baby device, asks to let another parent device join. |
| parent device status | `seesParentDevice`            | The baby unit's Parent devices list shows the given status on the row at a place.        |
| no Allow             | `offersNoAllowOn`             | The row at a place has no "Allow" button.                                                |
| Allow offered        | `offersAllowOn`               | The row at a place has the "Allow" button.                                               |
| no status line       | `seesNoParentDeviceStatus`    | The list shows no status on any row (the baby unit is not monitoring).                   |
