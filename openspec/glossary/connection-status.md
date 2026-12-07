# Acceptance glossary: connection-status

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term                 | DSL                   | Meaning                                                                                |
| -------------------- | --------------------- | -------------------------------------------------------------------------------------- |
| keep trying          | `keepsTrying`         | The parent taps Keep trying on the prompt; the tone chain counts from now on.          |
| stop from the prompt | `tapsStopOnThePrompt` | The parent taps Stop monitoring on the prompt; it stops at once, with no confirmation. |

## Observations

| Term                          | DSL                              | Meaning                                                                                 |
| ----------------------------- | -------------------------------- | --------------------------------------------------------------------------------------- |
| soft chain tones              | `hasHeardSoftTonesAt`            | The soft tones since the last start or Keep trying came at exactly the given offsets.   |
| urgent chain tones            | `hasHeardUrgentTonesAt`          | The urgent tones since the last start or Keep trying came at exactly the given offsets. |
| chain tones heard             | `chainTonesHeard`                | How many chain tones the device played so far (soft and urgent together).               |
| urgent vibration only         | `hasVibratedWithUrgentTonesOnly` | Urgent tones came with a short vibration, soft tones with none.                         |
| heard nothing                 | `hasHeardNothing`                | The device sounded no chain tone and no connection tone (the baby device never does).   |
| connected chime               | `hasHeardTheConnectedChime`      | The positive connection tone played this often since the last start.                    |
| prompt raised                 | `hasRaisedThePrompt`             | The 5-minute prompt was raised as a heads-up this often since the last start.           |
| prompt card                   | `seesPrompt`                     | The monitor screen shows the prompt card with Keep trying and Stop monitoring.          |
| no prompt card                | `seesNoPrompt`                   | The monitor screen shows no prompt card.                                                |
| not-connected notification    | `seesNotConnectedNotification`   | The persistent not-monitoring notification is up.                                       |
| no not-connected notification | `seesNoNotConnectedNotification` | The persistent not-monitoring notification is not up.                                   |
| cause hint                    | `seesCause`                      | The troubleshooter opens with the given cause.                                          |
| outage since start            | `seesOutageSinceStart`           | The outage clock still counts from the last start; Keep trying does not reset it.       |
