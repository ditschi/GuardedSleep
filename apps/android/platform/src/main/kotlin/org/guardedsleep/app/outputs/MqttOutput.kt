package org.guardedsleep.app.outputs

import java.time.Instant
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
    health: OutputHealth? = null,
) : OutputSink {
    private val delivery =
        OutputDelivery(Sender(), executor, clock, label = "mqtt", health = health)
    private var keepAliveScheduled = false

    /** The retained state last published, and the pause whose end is still to be published. */
    private var current = MqttClient.IDLE
    private var pauseSerial = 0

    /** Turns the output on for [config], or off (null): the broker's retained messages go first. */
    fun configure(config: MqttConfig?) {
        delivery.configure(config?.let { OutputDestination(MQTT_DESTINATION) })
        synchronized(this) {
            current = MqttClient.IDLE
            pauseSerial++
        }
        executor.execute {
            client.reconfigure(config)
            scheduleKeepAlive()
        }
    }

    override fun offer(body: String) = delivery.offer(body)

    /** The alarm is over; an alert or a pause that came after it keeps its state. */
    override fun linkRestored() {
        executor.execute(::endAlarm)
    }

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

    /** The state after an event; a pause also schedules its end, as the core sends no event. */
    private fun publishState(state: String, event: JSONObject?) {
        val serial =
            synchronized(this) {
                current = state
                ++pauseSerial
            }
        client.publishState(state)
        val until = event?.takeIf { state == PAUSED }?.optString("until")
        val untilMs = until?.let { runCatching { Instant.parse(it).toEpochMilli() }.getOrNull() }
        if (untilMs != null) {
            val delayMs = (untilMs - clock.wallMs()).coerceAtLeast(0)
            executor.schedule({ endPause(serial) }, delayMs, TimeUnit.MILLISECONDS)
        }
    }

    /** Back to idle, unless another state change came after the pause began. */
    private fun endPause(serial: Int) = idleIf { current == PAUSED && serial == pauseSerial }

    private fun endAlarm() = idleIf { current == ALARM }

    /** Publishes idle when [still] holds, so an alert or pause that came later keeps its state. */
    private fun idleIf(still: () -> Boolean) {
        val due = synchronized(this) { still().also { if (it) current = MqttClient.IDLE } }
        if (due) client.publishState(MqttClient.IDLE)
    }

    private inner class Sender : OutputSender {
        override fun send(destination: OutputDestination, body: String): SendOutcome {
            val outcome = client.publishEvent(body)
            if (outcome is SendOutcome.Delivered) {
                val json = runCatching { JSONObject(body) }.getOrNull()
                stateOf(json?.optString("event"))?.let { publishState(it, json) }
                scheduleKeepAlive()
            }
            return outcome
        }
    }

    private companion object {
        const val MQTT_DESTINATION = "mqtt"
        const val PAUSED = "paused"
        const val ALARM = "connection_alarm"
        const val KEEP_ALIVE_CHECK_S = 30L

        /** The retained state an event leads to; null for an event that leaves it as it is. */
        fun stateOf(event: String?): String? =
            when (event) {
                "noise_alert_started" -> "alert"
                "noise_alert_ended" -> MqttClient.IDLE
                "pause_started" -> PAUSED
                "connection_alarm" -> ALARM
                else -> null
            }
    }
}
