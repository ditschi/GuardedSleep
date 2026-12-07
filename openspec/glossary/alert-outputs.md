# Acceptance glossary: alert-outputs

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term             | DSL                       | Meaning                                                         |
| ---------------- | ------------------------- | --------------------------------------------------------------- |
| webhook on       | `turnsOnWebhook`          | The parent turns the webhook output on for a URL.               |
| webhook down     | `webhookDoesNotAnswer`    | Every try of the webhook fails as not reachable.                |
| webhook up again | `webhookAnswersAgain`     | Every try of the webhook is delivered again.                    |
| test event       | `sendsTestEvent`          | The parent taps "Send test event" in Settings > Smart home.     |
| MQTT on          | `turnsOnMqtt`             | The parent turns the MQTT output on for a broker host and port. |
| MQTT broker down | `mqttBrokerDoesNotAnswer` | Every connection to the MQTT broker fails as not reachable.     |

## Observations

| Term                   | DSL                                           | Meaning                                                                                                   |
| ---------------------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| webhook tries          | `seesWebhookTriesAfter`                       | The first event reached the webhook at these delays; the first try came after the alert.                  |
| MQTT tries             | `triesMqttDuringTheAlert`                     | The MQTT output tried the broker after the local alert had started.                                       |
| failed delivery shown  | `seesLastDeliveryFailedAtTheThirdTry`         | Settings > Smart home shows the moment the third try of the first failed alert event was given up.        |
| no extra alert channel | `seesNoAlertChannelStartWhenTheDeliveryFails` | The delivery fails within a minute and no display alert, vibration or warning tone starts in that second. |
| failed output hint     | `seesFailedOutputAsLowestReadinessHint`       | The readiness list ends with the failed-output hint.                                                      |
| no failed delivery     | `seesNoFailedDelivery`                        | Neither Settings nor the readiness list shows a failed delivery.                                          |
