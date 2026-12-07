package org.guardedsleep.app.outputs

import java.io.IOException
import java.io.InterruptedIOException
import javax.net.ssl.SSLException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import kotlin.time.toJavaDuration
import okhttp3.Dns
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.guardedsleep.app.net.AddressPolicy
import org.guardedsleep.app.net.AddressRefusedException
import org.guardedsleep.app.net.GuardedConnections

/**
 * The webhook output (design D5): one `POST` of the JSON body through the guarded client, each try
 * bounded by [callTimeout]. [confirmedHosts] are the hosts whose warning the parent confirmed: a
 * destination is treated as saved-local until its host is confirmed, so an internet address is
 * refused until then (see D3). The failure comes from a fixed set; nothing from the exception text
 * is kept, because it carries host and address.
 */
class WebhookSender(
    private val connections: GuardedConnections,
    private val dns: Dns,
    private val confirmedHosts: () -> Set<String>,
    private val callTimeout: Duration = 5.seconds,
) : OutputSender {
    override fun send(destination: OutputDestination, body: String): SendOutcome {
        val url =
            destination.url.toHttpUrlOrNull()
                ?: return SendOutcome.Failed(FailureReason.NotReachable)
        val policy =
            AddressPolicy.AlertOutput(
                savedLocal = true,
                encrypted = url.isHttps,
                warningConfirmed = url.host in confirmedHosts(),
            )
        val client =
            connections
                .httpClient(policy, dns)
                .newBuilder()
                .callTimeout(callTimeout.toJavaDuration())
                .build()
        val request =
            Request.Builder()
                .url(url)
                .post(body.toRequestBody("application/json; charset=utf-8".toMediaType()))
                .build()
        return try {
            client.newCall(request).execute().use { response ->
                if (response.isSuccessful) SendOutcome.Delivered
                else SendOutcome.Failed(FailureReason.Rejected(response.code))
            }
        } catch (e: IOException) {
            SendOutcome.Failed(classify(e))
        }
    }

    private fun classify(e: IOException): FailureReason {
        generateSequence<Throwable>(e) { it.cause }
            .forEach {
                if (it is AddressRefusedException) return FailureReason.NotLocalNotEncrypted
                if (it is SSLException) return FailureReason.CertificateError
                if (it is InterruptedIOException) return FailureReason.Timeout
            }
        return FailureReason.NotReachable
    }
}
