package org.guardedsleep.app.outputs

import java.net.ConnectException
import java.net.InetAddress
import java.net.Socket
import java.net.SocketAddress
import java.net.SocketTimeoutException
import javax.net.SocketFactory
import okhttp3.Dns
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.net.GuardedConnections
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/**
 * A failed webhook send leaves a log line with the output kind and the failure class only (design
 * D8): the exception text of a timeout or a refused connection holds host and address.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class OutputFailureLogTest {
    private val host = "ha-secret-host.example.test"
    private val password = "hunter2-webhook-password"
    private val token = "SECRETTOKEN0123"
    private val url = "http://$host:8123/api/webhook/$token"
    private val clock = ManualScheduler()

    private fun failingWith(error: () -> java.io.IOException) =
        object : SocketFactory() {
            private fun failing() =
                object : Socket() {
                    override fun connect(endpoint: SocketAddress, timeout: Int) = throw error()
                }

            override fun createSocket(): Socket = failing()

            override fun createSocket(h: String, p: Int): Socket = failing()

            override fun createSocket(h: String, p: Int, a: InetAddress, lp: Int): Socket =
                failing()

            override fun createSocket(h: InetAddress, p: Int): Socket = failing()

            override fun createSocket(h: InetAddress, p: Int, a: InetAddress, lp: Int) = failing()
        }

    private fun failedSend(error: () -> java.io.IOException): Pair<SendOutcome, String> {
        val dns = Dns { listOf(InetAddress.getByName("192.168.1.20")) }
        val sender =
            WebhookSender(GuardedConnections(failingWith(error), null), dns, { emptySet() })
        val delivery = OutputDelivery(sender, clock.executor(), clock, testBody = { "{}" })
        delivery.configure(OutputDestination(url))
        ShadowLog.clear()
        val outcome = delivery.sendTest()
        val logged = ShadowLog.getLogs().joinToString("\n") { "${it.tag} ${it.msg}" }
        return outcome to logged
    }

    private fun assertSecretFree(outcome: SendOutcome, logged: String) {
        assertTrue("a failed send is logged", logged.isNotBlank())
        assertTrue(
            "log line is kind and class only: $logged",
            logged.lines().all {
                Regex("""\S+ webhook: [a-z ]+""").matches(it)
            },
        )
        val shown = outcome.toString()
        for (secret in listOf(host, "192.168.1.20", password, token, "8123", "http")) {
            assertFalse("`$secret` in the log: $logged", logged.contains(secret))
            assertFalse("`$secret` in the shown reason: $shown", shown.contains(secret))
        }
    }

    @Test
    fun aTimeoutLogsTheFailureClassAndNeverTheDestination() {
        // spec: alert-outputs/failed-send-logs-no-secret-failure
        val (outcome, logged) =
            failedSend {
                SocketTimeoutException(
                    "connect to $host/192.168.1.20:8123 timed out, $url $password"
                )
            }
        assertTrue(outcome is SendOutcome.Failed)
        assertSecretFree(outcome, logged)
    }

    @Test
    fun aRefusedConnectionLogsTheFailureClassAndNeverTheDestination() {
        // spec: alert-outputs/failed-send-logs-no-secret-failure
        val (outcome, logged) =
            failedSend {
                ConnectException(
                    "Failed to connect to $host/192.168.1.20:8123 ($url) refused, $password"
                )
            }
        assertEquals(SendOutcome.Failed(FailureReason.NotReachable), outcome)
        assertSecretFree(outcome, logged)
    }
}
