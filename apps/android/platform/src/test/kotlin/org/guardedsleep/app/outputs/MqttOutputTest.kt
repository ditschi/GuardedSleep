package org.guardedsleep.app.outputs

import java.net.InetAddress
import java.net.Socket
import java.time.Instant
import kotlin.time.Duration.Companion.milliseconds
import org.guardedsleep.app.fixtures.ManualScheduler
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test

/** The retained state of the MQTT output follows every state change, not only the events. */
class MqttOutputTest {
    private val clock = ManualScheduler()
    private val broker = FakeMqttBroker()
    private val id = "abcd2345abcd2345abcd234567"
    private val client =
        MqttClient(
            MqttTransport { _ ->
                val socket = Socket(InetAddress.getLoopbackAddress(), broker.port)
                object : MqttLink {
                    override val input = socket.getInputStream()
                    override val output = socket.getOutputStream()

                    override fun setReadTimeout(ms: Int) {
                        socket.soTimeout = ms
                    }

                    override fun close() = socket.close()
                }
            },
            clock,
            ackTimeout = 300.milliseconds,
        )
    private val output = MqttOutput(client, clock.executor(), clock)

    @After fun stop() = broker.close()

    private fun turnOn() {
        output.configure(
            MqttConfig(
                MqttEndpoint("192.168.1.20", broker.port, tls = false),
                user = null,
                password = null,
                installId = id,
            )
        )
        clock.advanceBy(1_000)
    }

    private fun states() =
        broker.publishes.filter { it.topic == "guardedsleep/$id/state" }.map { it.payload }

    private fun pauseEvent(minutes: Long): String {
        val now = Instant.ofEpochMilli(clock.wallMs())
        return """{"event":"pause_started","ts":"$now","until":"${now.plusSeconds(minutes * 60)}"}"""
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun theRetainedStateReturnsToIdleWhenThePauseEnds() {
        turnOn()
        output.offer(pauseEvent(30))
        clock.advanceBy(1_000)
        assertEquals(listOf("idle", "paused"), states())

        clock.advanceBy(30 * 60_000)

        assertEquals(listOf("idle", "paused", "idle"), states())
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun aLaterAlertIsNotOverwrittenByTheEndOfAnEarlierPause() {
        turnOn()
        output.offer(pauseEvent(30))
        clock.advanceBy(1_000)
        output.offer("""{"event":"noise_alert_started","ts":"t","level":50}""")
        clock.advanceBy(1_000)

        clock.advanceBy(30 * 60_000)

        assertEquals(listOf("idle", "paused", "alert"), states())
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun theRetainedStateReturnsToIdleWhenTheLinkIsVerifiedAgain() {
        turnOn()
        output.offer("""{"event":"connection_alarm","ts":"t","stage":2}""")
        clock.advanceBy(1_000)
        assertEquals(listOf("idle", "connection_alarm"), states())

        output.linkRestored()
        clock.advanceBy(1_000)

        assertEquals(listOf("idle", "connection_alarm", "idle"), states())
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun aRestoredLinkDoesNotOverwriteAnAlertOrAPause() {
        turnOn()
        output.offer("""{"event":"noise_alert_started","ts":"t","level":50}""")
        clock.advanceBy(1_000)

        output.linkRestored()
        clock.advanceBy(1_000)

        assertEquals(listOf("idle", "alert"), states())
    }
}
