package org.guardedsleep.app.fixtures

import kotlin.math.absoluteValue
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.outputs.FailureReason
import org.guardedsleep.app.outputs.SendOutcome
import org.guardedsleep.app.ui.model.ReadinessIssue

private const val FAILURE_SECONDS = 60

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

    /** The webhook answers again: every try is delivered. */
    fun webhookAnswersAgain() = driver.webhookDelivers()

    /** The parent taps "Send test event" in Settings › Smart home. */
    fun sendsTestEvent() = driver.sendTestEvent()

    /**
     * Settings › Smart home shows "Last delivery failed at ..." for the moment the third try of the
     * first failed alert event was given up (the contract carries the wall time; the screen formats
     * it).
     */
    fun seesLastDeliveryFailedAtTheThirdTry() {
        val tries = driver.webhookTries()
        val first = tries.firstOrNull()?.body
        val expected = tries.filter { it.body == first }.maxOfOrNull { it.wallMs }
        val at = me.settings.value.smartHome.lastFailureWallMs
        check(at != null && at == expected) {
            "smart home last failure at $at, expected the third try at $expected"
        }
    }

    /**
     * The delivery fails within the next minute, and no display alert, vibration or warning tone
     * starts in the second in which it does (the failure adds no channel of its own).
     */
    fun seesNoAlertChannelStartWhenTheDeliveryFails() {
        repeat(FAILURE_SECONDS) {
            val before = driver.alertStarts(role)
            driver.advance(1.seconds.inWholeMilliseconds)
            if (me.settings.value.smartHome.lastFailureWallMs != null) {
                val after = driver.alertStarts(role)
                check(after == before) {
                    "$role started $after when the delivery failed, had $before"
                }
                return
            }
        }
        error("the delivery did not fail within $FAILURE_SECONDS s")
    }

    /** The readiness list ends with the failed-output hint, below every other item. */
    fun seesFailedOutputAsLowestReadinessHint() {
        val list = me.parent.value.readiness
        check(list.lastOrNull() == ReadinessIssue.OUTPUT_DELIVERY_FAILED) {
            "readiness list $list does not end with the failed-output hint"
        }
    }

    /** Neither Settings › Smart home nor the readiness list shows a failed delivery. */
    fun seesNoFailedDelivery() {
        val at = me.settings.value.smartHome.lastFailureWallMs
        val list = me.parent.value.readiness
        check(at == null && ReadinessIssue.OUTPUT_DELIVERY_FAILED !in list) {
            "failed delivery still shown: settings $at, readiness $list"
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
