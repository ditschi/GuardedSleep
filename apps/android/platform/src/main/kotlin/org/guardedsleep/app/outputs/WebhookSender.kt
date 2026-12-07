package org.guardedsleep.app.outputs

import java.io.IOException
import java.io.InterruptedIOException
import javax.net.ssl.SSLException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import okhttp3.Dns
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import org.guardedsleep.app.net.AddressPolicy
import org.guardedsleep.app.net.AddressRefusedException
import org.guardedsleep.app.net.CertificateChangedException
import org.guardedsleep.app.net.CertificatePin
import org.guardedsleep.app.net.CertificateUntrustedException
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.net.JsonPost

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
    /** The pinned leaf SHA-256 (lower-case hex) of a destination key `scheme://host:port`. */
    private val pinFor: (String) -> String? = { null },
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
        return try {
            val code =
                connections.postJson(
                    JsonPost(url, body, callTimeout),
                    policy,
                    dns,
                    destinationKey(destination.url)?.let(pinFor)?.let(::CertificatePin),
                )
            if (code in 200..299) SendOutcome.Delivered
            else SendOutcome.Failed(FailureReason.Rejected(code))
        } catch (e: IOException) {
            SendOutcome.Failed(classify(e))
        }
    }

    private fun classify(e: IOException): FailureReason {
        val causes = generateSequence<Throwable>(e) { it.cause }.toList()
        // The trust manager's exceptions sit below an SSLException: they decide first.
        causes.forEach {
            when (it) {
                is CertificateUntrustedException ->
                    return FailureReason.CertificateUntrusted(it.sha256)
                is CertificateChangedException -> return FailureReason.CertificateChanged(it.sha256)
            }
        }
        causes.forEach {
            if (it is AddressRefusedException) return FailureReason.NotLocalNotEncrypted
            if (it is SSLException) return FailureReason.CertificateError
            if (it is InterruptedIOException) return FailureReason.Timeout
        }
        return FailureReason.NotReachable
    }
}
