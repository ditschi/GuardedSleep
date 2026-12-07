package org.guardedsleep.app.outputs

import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.SocketAddress
import java.util.concurrent.TimeUnit
import javax.net.SocketFactory
import kotlin.time.Duration.Companion.milliseconds
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import okhttp3.Dns
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.net.leafFingerprint
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The real webhook sender over the guarded client (design D5): the test socket factory sends every
 * connect to the local [server], so its request count proves what left the device.
 */
class WebhookSenderTest {
    private val server = MockWebServer()
    private val target = MockWebServer()
    private val host = "gs.example.test"
    private val body = """{"event":"noise_alert_started"}"""

    @After
    fun stop() {
        server.close()
        target.close()
    }

    private fun toServer(to: MockWebServer = server) =
        object : SocketFactory() {
            private fun redirected() =
                object : Socket() {
                    override fun connect(endpoint: SocketAddress, timeout: Int) =
                        super.connect(InetSocketAddress(to.hostName, to.port), timeout)
                }

            override fun createSocket(): Socket = redirected()

            override fun createSocket(h: String, p: Int): Socket = redirected()

            override fun createSocket(h: String, p: Int, a: InetAddress, lp: Int): Socket =
                redirected()

            override fun createSocket(h: InetAddress, p: Int): Socket = redirected()

            override fun createSocket(h: InetAddress, p: Int, a: InetAddress, lp: Int) =
                redirected()
        }

    private fun resolvesTo(address: String) = Dns { listOf(InetAddress.getByName(address)) }

    private fun sender(
        address: String,
        confirmed: Set<String> = emptySet(),
        trust: GuardedConnections.TestTrust? = null,
    ) =
        WebhookSender(
            GuardedConnections(toServer(), trust),
            resolvesTo(address),
            { confirmed },
            callTimeout = 300.milliseconds,
        )

    private fun local(path: String = "/api/webhook/gs") = OutputDestination("http://$host$path")

    private fun ok() = server.enqueue(MockResponse.Builder().code(200).build())

    @Test
    fun aLocalWebhookGetsOneJsonPostAndAnswers2xxAsDelivered() {
        server.start()
        ok()
        val outcome = sender("192.168.1.20").send(local(), body)
        assertEquals(SendOutcome.Delivered, outcome)
        assertEquals(1, server.requestCount)
        val request = server.takeRequest(1, TimeUnit.SECONDS)
        assertEquals("POST", request?.method)
        assertEquals("/api/webhook/gs", request?.url?.encodedPath)
        assertTrue(request?.headers?.get("Content-Type")?.startsWith("application/json") == true)
        assertEquals(body, request?.body?.utf8())
    }

    @Test
    fun anotherStatusIsAFailureWithItsCode() {
        server.start()
        server.enqueue(MockResponse.Builder().code(401).build())
        assertEquals(
            SendOutcome.Failed(FailureReason.Rejected(401)),
            sender("192.168.1.20").send(local(), body),
        )
    }

    @Test
    fun aRedirectIsNotFollowedAndReportsItsCode() {
        // spec: alert-outputs/redirect-is-not-followed-attack
        server.start()
        target.start()
        server.enqueue(
            MockResponse.Builder()
                .code(302)
                .addHeader("Location", target.url("/x").toString())
                .build()
        )
        assertEquals(
            SendOutcome.Failed(FailureReason.Rejected(302)),
            sender("192.168.1.20").send(local(), body),
        )
        assertEquals("nothing reaches the redirect target", 0, target.requestCount)
    }

    @Test
    fun aWebhookThatDoesNotAnswerTimesOut() {
        // spec: alert-outputs/webhook-times-out-during-an-alert
        server.start()
        server.enqueue(MockResponse.Builder().code(200).headersDelay(2, TimeUnit.SECONDS).build())
        assertEquals(
            SendOutcome.Failed(FailureReason.Timeout),
            sender("192.168.1.20").send(local(), body),
        )
    }

    @Test
    fun anInternetAddressInClearIsRefusedBeforeAnythingIsSent() {
        // spec: alert-outputs/internet-destination-in-clear-refused-failure
        server.start()
        ok()
        assertEquals(
            SendOutcome.Failed(FailureReason.NotLocalNotEncrypted),
            sender("203.0.113.5").send(local(), body),
        )
        assertEquals(0, server.requestCount)
    }

    private val held =
        HeldCertificate.Builder().addSubjectAlternativeName(host).commonName(host).build()

    private fun startTls() {
        val serverTls = HandshakeCertificates.Builder().heldCertificate(held).build()
        server.useHttps(serverTls.sslSocketFactory())
        server.start()
    }

    private fun trusting(): GuardedConnections.TestTrust {
        val client = HandshakeCertificates.Builder().addTrustedCertificate(held.certificate).build()
        return GuardedConnections.TestTrust(client.sslSocketFactory(), client.trustManager)
    }

    @Test
    fun anInternetHostOverTlsIsSentToAfterTheWarningWasConfirmed() {
        // spec: alert-outputs/internet-destination-over-https-after-the-warning
        startTls()
        ok()
        val outcome =
            sender("203.0.113.5", confirmed = setOf(host), trust = trusting())
                .send(OutputDestination("https://$host/hook"), body)
        assertEquals(SendOutcome.Delivered, outcome)
        assertEquals(1, server.requestCount)
    }

    @Test
    fun anInternetHostOverTlsIsNotSentToBeforeTheWarningWasConfirmed() {
        // spec: alert-outputs/internet-destination-over-https-after-the-warning
        startTls()
        ok()
        val outcome =
            sender("203.0.113.5", trust = trusting())
                .send(OutputDestination("https://$host/hook"), body)
        assertEquals(SendOutcome.Failed(FailureReason.NotLocalNotEncrypted), outcome)
        assertEquals(0, server.requestCount)
    }

    @Test
    fun anUntrustedCertificateStopsAfterTheHandshakeWithItsFingerprint() {
        startTls()
        ok()
        val outcome =
            sender("203.0.113.5", confirmed = setOf(host))
                .send(OutputDestination("https://$host/hook"), body)
        assertEquals(
            SendOutcome.Failed(
                FailureReason.CertificateUntrusted(leafFingerprint(held.certificate))
            ),
            outcome,
        )
        assertEquals(0, server.requestCount)
    }
}
