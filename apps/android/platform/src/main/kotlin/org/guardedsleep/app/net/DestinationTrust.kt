// aihealth: disable=primitive_obsession -- X509ExtendedTrustManager fixes six overrides whose
// authType is a JDK String; they cannot take a domain type
package org.guardedsleep.app.net

import java.net.Socket
import java.security.KeyStore
import java.security.MessageDigest
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLEngine
import javax.net.ssl.TrustManagerFactory
import javax.net.ssl.X509ExtendedTrustManager
import javax.net.ssl.X509TrustManager

/** The chain is not trusted and no pin exists: the trust step (D7); [sha256] is the leaf's. */
class CertificateUntrustedException(val sha256: String) :
    CertificateException("certificate not trusted")

/** A pinned destination presented another leaf (D7); [sha256] is the presented one. */
class CertificateChangedException(val sha256: String) : CertificateException("certificate changed")

/** The pinned leaf: lower-case hex SHA-256 of its DER encoding (see [leafFingerprint]). */
@JvmInline value class CertificatePin(val sha256: String)

/** Lower-case hex SHA-256 of the leaf's DER encoding: the format of every stored pin. */
fun leafFingerprint(leaf: X509Certificate): String =
    MessageDigest.getInstance("SHA-256").digest(leaf.encoded).joinToString("") { "%02x".format(it) }

/** What the server presented in the handshake. */
private class Presented(val chain: Array<X509Certificate>, val authType: String)

/**
 * The trust decision of one destination (add-local-alert-outputs D7). With a [pin] only the leaf's
 * SHA-256 counts, compared in constant time, whatever its issuer, host name or dates; the [anchors]
 * are never asked, so a publicly valid certificate cannot take over a pinned destination. Without a
 * pin the [anchors] (the system's, or a test stand-in) decide. The host name check is the caller's:
 * OkHttp's verifier, or the default verifier on a raw `SSLSocket` (MQTT), skipped for a pin.
 * Exceptions carry only the public fingerprint, never a host or address.
 */
class DestinationTrust(
    private val pin: CertificatePin?,
    private val anchors: X509TrustManager = systemAnchors(),
) : X509ExtendedTrustManager() {
    private fun verify(presented: Presented) {
        val chain = presented.chain
        val authType = presented.authType
        val leaf = chain.firstOrNull() ?: throw CertificateException("empty chain")
        val fingerprint = leafFingerprint(leaf)
        if (pin != null) {
            if (
                !MessageDigest.isEqual(
                    fingerprint.toByteArray(),
                    pin.sha256.lowercase().toByteArray(),
                )
            ) {
                throw CertificateChangedException(fingerprint)
            }
            return
        }
        try {
            anchors.checkServerTrusted(chain, authType)
        } catch (_: CertificateException) {
            throw CertificateUntrustedException(fingerprint)
        }
    }

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String) =
        verify(Presented(chain, authType))

    override fun checkServerTrusted(chain: Array<X509Certificate>, authType: String, s: Socket?) =
        verify(Presented(chain, authType))

    override fun checkServerTrusted(
        chain: Array<X509Certificate>,
        authType: String,
        engine: SSLEngine?,
    ) = verify(Presented(chain, authType))

    // Never called for a client: this is a client-only trust; refuse rather than guess.
    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String) =
        throw CertificateException("client certificates are not used")

    override fun checkClientTrusted(chain: Array<X509Certificate>, authType: String, s: Socket?) =
        checkClientTrusted(chain, authType)

    override fun checkClientTrusted(
        chain: Array<X509Certificate>,
        authType: String,
        engine: SSLEngine?,
    ) = checkClientTrusted(chain, authType)

    override fun getAcceptedIssuers(): Array<X509Certificate> = anchors.acceptedIssuers

    companion object {
        /** The platform's default anchors (system issuers only, D3). */
        fun systemAnchors(): X509TrustManager =
            TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm())
                .apply { init(null as KeyStore?) }
                .trustManagers
                .filterIsInstance<X509TrustManager>()
                .first()
    }
}

/**
 * A TLS context whose handshakes use [trust]; its socket factory goes to OkHttp or a raw socket.
 */
fun tlsContext(trust: DestinationTrust): SSLContext =
    SSLContext.getInstance("TLS").apply { init(null, arrayOf(trust), null) }
