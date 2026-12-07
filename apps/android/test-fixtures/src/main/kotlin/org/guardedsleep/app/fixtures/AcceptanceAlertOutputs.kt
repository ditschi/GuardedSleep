package org.guardedsleep.app.fixtures

import kotlin.math.absoluteValue
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.outputs.FailureReason
import org.guardedsleep.app.outputs.SendOutcome

/**
 * Acceptance verbs of the `alert-outputs` capability (the parent's webhook output). Adding a verb
 * for this capability touches this file and `openspec/glossary/alert-outputs.md` only.
 */
interface AlertOutputsVerbs : DeviceContext {
    /** The parent turns the webhook output on for [url]. */
    fun turnsOnWebhook(url: String) = driver.turnOnWebhook(url)

    /** The webhook does not answer: every try fails as not reachable. */
    fun webhookDoesNotAnswer() =
        driver.webhookAnswers(SendOutcome.Failed(FailureReason.NotReachable))

    /**
     * The first event reached the webhook at these [delays] after its first try (each within
     * [tolerance]), and that first try came after the local alert started. Later events of the
     * alert (volume steps) have tries of their own and are not judged here (by design: the queue's
     * cap, edit and stop rules are asserted in `OutputDeliveryTest`).
     */
    fun seesWebhookTriesAfter(delays: List<Duration>, tolerance: Duration = 1.seconds) {
        val all = driver.webhookTries()
        val tries = all.filter { it.body == all.firstOrNull()?.body }
        val first = tries.firstOrNull()?.atMs ?: 0
        val seen = tries.map { (it.atMs - first).milliseconds }
        check(
            seen.size == delays.size &&
                seen.zip(delays).all { (a, b) -> (a - b).absoluteValue <= tolerance }
        ) {
            "webhook tries at $seen, expected $delays"
        }
        check((tries.firstOrNull()?.alertsStarted ?: 0) > 0) {
            "the first try came before the local alert"
        }
    }

    /** The parent turns the MQTT output on for the broker at [host]:[port]. */
    fun turnsOnMqtt(host: String, port: Int = 1883) = driver.turnOnMqtt(host, port)

    /** The MQTT broker does not answer: every connection fails as not reachable. */
    fun mqttBrokerDoesNotAnswer() = driver.mqttBrokerDown()

    /** The MQTT output tried the broker after the local alert had started (never before). */
    fun triesMqttDuringTheAlert() {
        val tries = driver.mqttTries()
        check(tries.any { it.alertsStarted > 0 }) { "no MQTT try during the alert: $tries" }
    }
}
