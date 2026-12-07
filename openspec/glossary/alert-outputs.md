# Acceptance glossary: alert-outputs

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term             | DSL                       | Meaning                                                         |
| ---------------- | ------------------------- | --------------------------------------------------------------- |
| webhook on       | `turnsOnWebhook`          | The parent turns the webhook output on for a URL.               |
| webhook down     | `webhookDoesNotAnswer`    | Every try of the webhook fails as not reachable.                |
| MQTT on          | `turnsOnMqtt`             | The parent turns the MQTT output on for a broker host and port. |
| MQTT broker down | `mqttBrokerDoesNotAnswer` | Every connection to the MQTT broker fails as not reachable.     |

## Observations

| Term          | DSL                       | Meaning                                                                                  |
| ------------- | ------------------------- | ---------------------------------------------------------------------------------------- |
| webhook tries | `seesWebhookTriesAfter`   | The first event reached the webhook at these delays; the first try came after the alert. |
| MQTT tries    | `triesMqttDuringTheAlert` | The MQTT output tried the broker after the local alert had started.                      |
