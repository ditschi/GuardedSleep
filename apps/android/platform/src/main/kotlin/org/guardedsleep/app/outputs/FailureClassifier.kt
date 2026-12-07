package org.guardedsleep.app.outputs

import java.io.IOException
import java.io.InterruptedIOException
import javax.net.ssl.SSLException
import org.guardedsleep.app.net.AddressRefusedException
import org.guardedsleep.app.net.CertificateChangedException
import org.guardedsleep.app.net.CertificateUntrustedException

/**
 * The failure class of an I/O error, shared by the webhook and MQTT senders (design D8): a fixed
 * set, nothing from the exception text is kept, because it carries host and address.
 */
fun classifyFailure(e: IOException): FailureReason {
    val causes = generateSequence<Throwable>(e) { it.cause }.toList()
    // The trust manager's exceptions sit below an SSLException: they decide first.
    causes.forEach {
        when (it) {
            is CertificateUntrustedException -> return FailureReason.CertificateUntrusted(it.sha256)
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
