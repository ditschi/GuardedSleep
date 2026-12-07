# Acceptance glossary: alert-outputs

Rows of the acceptance vocabulary for this capability (see [`openspec/glossary.md`](../glossary.md) for the rules). The DSL verbs live in the matching `Acceptance*.kt` file in `apps/android/test-fixtures`.

## Actions

| Term         | DSL                    | Meaning                                           |
| ------------ | ---------------------- | ------------------------------------------------- |
| webhook on   | `turnsOnWebhook`       | The parent turns the webhook output on for a URL. |
| webhook down | `webhookDoesNotAnswer` | Every try of the webhook fails as not reachable.  |

## Observations

| Term          | DSL                     | Meaning                                                                                  |
| ------------- | ----------------------- | ---------------------------------------------------------------------------------------- |
| webhook tries | `seesWebhookTriesAfter` | The first event reached the webhook at these delays; the first try came after the alert. |
