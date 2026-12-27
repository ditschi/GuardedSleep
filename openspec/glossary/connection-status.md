# Acceptance glossary: connection-status

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term                 | DSL                   | Meaning                                                                                |
| -------------------- | --------------------- | -------------------------------------------------------------------------------------- |
| keep trying          | `keepsTrying`         | The parent taps Keep trying on the prompt; the tone chain counts from now on.          |
| stop from the prompt | `tapsStopOnThePrompt` | The parent taps Stop monitoring on the prompt; it stops at once, with no confirmation. |

## Observations

| Term                          | DSL                              | Meaning                                                                                     |
| ----------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------- |
| soft chain tones              | `hasHeardSoftTonesAt`            | The soft tones since the last start or Keep trying came at exactly the given offsets.       |
| urgent chain tones            | `hasHeardUrgentTonesAt`          | The urgent tones since the last start or Keep trying came at exactly the given offsets.     |
| chain tones heard             | `chainTonesHeard`                | How many chain tones the device played so far (soft and urgent together).                   |
| urgent vibration only         | `hasVibratedWithUrgentTonesOnly` | Urgent tones came with a short vibration, soft tones with none.                             |
| heard nothing                 | `hasHeardNothing`                | The device sounded no chain tone and no connection tone (the baby device never does).       |
| connected chime               | `hasHeardTheConnectedChime`      | The positive connection tone played this often since the last start.                        |
| prompt raised                 | `hasRaisedThePrompt`             | The 5-minute prompt was raised as a heads-up this often since the last start.               |
| parent chip                   | `seesParentChip`                 | The baby kiosk's chip is green, grey or orange, as the core link states of all parents say. |
| prompt card                   | `seesPrompt`                     | The monitor screen shows the prompt card with Keep trying and Stop monitoring.              |
| no prompt card                | `seesNoPrompt`                   | The monitor screen shows no prompt card.                                                    |
| not-connected notification    | `seesNotConnectedNotification`   | The persistent not-monitoring notification is up.                                           |
| no not-connected notification | `seesNoNotConnectedNotification` | The persistent not-monitoring notification is not up.                                       |
| cause hint                    | `seesCause`                      | The troubleshooter opens with the given cause.                                              |
| outage since start            | `seesOutageSinceStart`           | The outage clock still counts from the last start; Keep trying does not reset it.           |
| places-full notice            | `seesPlacesFullNotice`           | The parent device shows the places-full notice (stopped, until OK).                         |
| places-full notice later      | `eventuallySeesPlacesFullNotice` | The places-full notice shows within the given time of the start.                            |
| no places-full notice         | `seesNoPlacesFullNotice`         | The parent device shows no places-full notice.                                              |
| OK on the notice              | `acknowledgesPlacesFull`         | The parent taps OK on the places-full notice; Home follows.                                 |
| places-full notification      | `seesPlacesFullNotification`     | The one soft places-full notification is up, with no connection name.                       |
| no places-full notification   | `seesNoPlacesFullNotification`   | The places-full notification is not up.                                                     |
| monitoring                    | `isMonitoring`                   | The device is monitoring (the monitoring screen shows).                                     |
| not monitoring                | `isNotMonitoring`                | The device is not monitoring.                                                               |
| places-taken cause            | `seesPlacesTakenCause`           | The alarm's cause line says the places are taken, without a connection name.                |
| parent devices count          | `seesParentDevicesConnected`     | The baby screen says "N of 2 parent devices connected" (2 places, however many are saved).  |
| no parent names on touch-wake | `seesNoParentNamesOnTouchWake`   | The baby's touch-wake screen names no parent device.                                        |
| connected marked              | `seesConnectedMarkedOn`          | The baby's connection list marks exactly the given connections as connected.                |
| other-parent line             | `seesOtherParentLine`            | The parent's quiet line says another parent device is (not) connected.                      |
| no other-parent line          | `seesNoOtherParentLine`          | The parent shows no other-parent line.                                                      |
| stays connected               | `staysConnectedFor`              | The device shows Connected at every moment while the given time passes.                     |
| level 1 stage                 | `seesTheWarningStage`            | The link is not up and the escalation level is 1.                                           |
| outage time                   | `seesTheOutageFor`               | The outage the monitor counts has lasted the given time.                                    |
| no listen or talk             | `cannotListenOrTalk`             | The link is down and Talk is unavailable because not connected.                             |
| Quiet running                 | `seesQuietRunning`               | A Quiet is running on the parent device.                                                    |
