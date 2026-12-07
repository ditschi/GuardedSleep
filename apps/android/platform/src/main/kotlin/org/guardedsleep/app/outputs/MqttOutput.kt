package org.guardedsleep.app.outputs

import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.link.Clock
import org.json.JSONObject

/**
 * The MQTT output as an [OutputSink] (design D4, D6): the same bounded queue as the webhook over an
 * [OutputSender] that publishes each event at QoS 1 and keeps the retained state in step. The
 * client's connection runs on [executor], so the local alert never waits for the broker.
 */
class MqttOutput(
    private val client: MqttClient,
    private val executor: ScheduledExecutorService,
    private val clock: Clock,
) : OutputSink {
    private val delivery = OutputDelivery(Sender(), executor, clock, label = "mqtt")
    private var keepAliveScheduled = false

    /** Turns the output on for [config], or off (null): the broker's retained messages go first. */
    fun configure(config: MqttConfig?) {
        delivery.configure(config?.let { OutputDestination(MQTT_DESTINATION) })
        executor.execute {
            client.reconfigure(config)
            scheduleKeepAlive()
        }
    }

    override fun offer(body: String) = delivery.offer(body)

    override fun stop() {
        delivery.stop()
        executor.execute { client.close() }
    }

    /** "Send test event": one try, the outcome is the result shown to the parent. */
    fun sendTest(): SendOutcome = delivery.sendTest()

    @Synchronized
    private fun scheduleKeepAlive() {
        if (keepAliveScheduled) return
        keepAliveScheduled = true
        executor.schedule(::pingAndReschedule, KEEP_ALIVE_CHECK_S, TimeUnit.SECONDS)
    }

    private fun pingAndReschedule() {
        synchronized(this) { keepAliveScheduled = false }
        if (client.keepAlive()) scheduleKeepAlive()
    }

    private inner class Sender : OutputSender {
        override fun send(destination: OutputDestination, body: String): SendOutcome {
            val outcome = client.publishEvent(body)
            if (outcome is SendOutcome.Delivered) {
                stateOf(body)?.let { client.publishState(it) }
                scheduleKeepAlive()
            }
            return outcome
        }
    }

    private companion object {
        const val MQTT_DESTINATION = "mqtt"
        const val KEEP_ALIVE_CHECK_S = 30L

        /** The retained state an event leads to; null for an event that leaves it as it is. */
        fun stateOf(body: String): String? =
            when (runCatching { JSONObject(body).optString("event") }.getOrNull()) {
                "noise_alert_started" -> "alert"
                "noise_alert_ended" -> "idle"
                "pause_started" -> "paused"
                "connection_alarm" -> "connection_alarm"
                else -> null
            }
    }
}
