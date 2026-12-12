// aihealth: disable=primitive_obsession -- the JDK SocketFactory overloads (host, port, local port)
// are fixed by the abstract class the counting factory must implement.
package org.guardedsleep.app.net

import java.io.FilterInputStream
import java.io.InputStream
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Proxy
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.TimeUnit
import javax.net.SocketFactory
import javax.net.ssl.SSLSocket
import javax.net.ssl.SSLSocketFactory
import javax.net.ssl.X509TrustManager
import kotlin.time.Duration
import kotlin.time.toJavaDuration
import okhttp3.Dns
import okhttp3.HttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.WebSocket
import okhttp3.WebSocketListener

/**
 * The one place a socket or HTTP client of the app is created (add-offline-lan design "Android
 * cleartext"; `ConnectionFactoryGuardTest` fails on any other construction site). Cleartext `ws://`
 * and `http://` pass only toward a private LAN literal address ([PrivateAddressCheck]); `wss://`
 * and `https://` pass to any host. The network security config is permissive for cleartext because
 * it cannot express address ranges, so this check is what keeps a release build off the internet in
 * cleartext.
 */
class GuardedConnections
internal constructor(
    private val socketFactory: SocketFactory,
    /** Tests only: a trust anchor for a held test certificate; production keeps the system's. */
    private val tls: TestTrust? = null,
) {
    constructor() : this(SocketFactory.getDefault())

    internal class TestTrust(val factory: SSLSocketFactory, val manager: X509TrustManager)

    // No redirects: a `wss://` or private `ws://` answer must not send us to a cleartext address
    // that this check never saw.
    // No proxy (AGENTS.md §7.8): a system proxy would resolve the name past the address check.
    // No permessage-deflate: OkHttp always offers it, and a small compressed frame could inflate
    // to gigabytes before any size check runs, so the offer is stripped (an application
    // interceptor: OkHttp skips network interceptors for WebSockets) and a server that
    // negotiates it anyway is refused (RFC 7692; the extension is optional for the server).
    private val base: OkHttpClient =
        OkHttpClient.Builder()
            .proxy(Proxy.NO_PROXY)
            .followRedirects(false)
            .followSslRedirects(false)
            .addInterceptor(NoCompressionInterceptor)
            .build()

    /** The client [openWebSocket] builds on; tests only. */
    internal fun webSocketClient(
        connectTimeout: Duration,
        readTimeout: Duration,
        budget: ReceiveBudget = ReceiveBudget(),
    ): OkHttpClient =
        base
            .newBuilder()
            // Every socket from this factory counts its received bytes (C19, `ReceiveBudget`).
            .socketFactory(CountingSocketFactory(budget))
            .connectTimeout(connectTimeout.inWholeMilliseconds, TimeUnit.MILLISECONDS)
            .readTimeout(readTimeout.inWholeMilliseconds, TimeUnit.MILLISECONDS)
            .build()

    /** True when a connection to [url] is allowed; never resolves a name. */
    fun allows(url: String): Boolean {
        val scheme = SCHEMES.firstOrNull { url.startsWith("$it://") } ?: return false
        val authority =
            url.substring(scheme.length + SCHEME_SEPARATOR).takeWhile { it !in AUTHORITY_END }
        val host = UrlAuthority.hostOf(authority) ?: return false
        return scheme in TLS_SCHEMES || PrivateAddressCheck.isPrivateLiteral(host)
    }

    /**
     * One `POST` of [post] through [httpClient] with [policy], bounded as a whole by its timeout;
     * returns the status code. The call is made here because only this file may start one
     * (`ConnectionFactoryGuardTest`). Throws [java.io.IOException] when nothing answered.
     */
    fun postJson(
        post: JsonPost,
        policy: AddressPolicy,
        dns: Dns,
        pin: CertificatePin? = null,
    ): Int {
        val client =
            httpClient(policy, dns, pin)
                .newBuilder()
                .callTimeout(post.timeout.toJavaDuration())
                .build()
        val request =
            Request.Builder()
                .url(post.url)
                .post(post.json.toRequestBody("application/json; charset=utf-8".toMediaType()))
                .build()
        return client.newCall(request).execute().use { it.code }
    }

    /**
     * An HTTP client that resolves through [dns] and checks every resolved address against [policy]
     * at each new connection (never only at save time), connects only to the checked addresses,
     * uses no proxy and follows no redirect. TLS trust is [DestinationTrust] with the leaf [pin] of
     * the destination, if any.
     */
    fun httpClient(
        policy: AddressPolicy = AddressPolicy.LanOnly,
        dns: Dns = Dns.SYSTEM,
        pin: CertificatePin? = null,
    ): OkHttpClient {
        val trust = DestinationTrust(pin, tls?.manager ?: DestinationTrust.systemAnchors())
        return OkHttpClient.Builder()
            .dns(GuardedDns(policy, dns))
            .socketFactory(socketFactory)
            // A system proxy would resolve the name itself, past the check.
            .proxy(Proxy.NO_PROXY)
            .followRedirects(false)
            .followSslRedirects(false)
            .sslSocketFactory(tlsContext(trust).socketFactory, trust)
            // A pinned leaf is accepted whatever its host name (D7); without a pin the default
            // verifier stays.
            .apply { if (pin != null) hostnameVerifier { _, _ -> true } }
            .build()
    }

    /**
     * A connected TCP socket to [target] for a raw protocol (MQTT), after the same address check as
     * [httpClient] (every resolved address against [policy], at this connection) and only to the
     * checked addresses. A TLS target is handshaken here with [DestinationTrust] and the leaf pin
     * of the target, if any: the trust decision falls before the caller can write a byte. Without a
     * pin the host name is checked (`endpointIdentificationAlgorithm = "HTTPS"`); a pin passes
     * whatever the name (D7). Throws [java.io.IOException]; the socket is closed on every failure.
     */
    fun openSocket(
        target: SocketTarget,
        policy: AddressPolicy,
        dns: Dns,
    ): Socket {
        val timeoutMs = target.timeout.inWholeMilliseconds.toInt()
        val pin = target.pin
        val plain = socketFactory.createSocket()
        try {
            val addresses = GuardedDns(policy, dns).lookup(target.host)
            plain.connect(InetSocketAddress(addresses.first(), target.port), timeoutMs)
            plain.soTimeout = timeoutMs
            if (!target.tls) return plain
            val trust = DestinationTrust(pin, tls?.manager ?: DestinationTrust.systemAnchors())
            val secured =
                tlsContext(trust).socketFactory.createSocket(plain, target.host, target.port, true)
                    as SSLSocket
            if (pin == null) {
                secured.sslParameters =
                    secured.sslParameters.apply { endpointIdentificationAlgorithm = "HTTPS" }
            }
            secured.startHandshake()
            return secured
        } catch (e: java.io.IOException) {
            plain.close()
            throw e
        }
    }

    /**
     * The one listening socket of the app: the baby's LAN signaling listener (`add-offline-lan`
     * 2.1), bound to all interfaces on [port]. Who may talk to it is the caller's peer check and
     * the relay's admission challenge. Throws [java.io.IOException] when the port is taken.
     */
    fun listen(port: Int): ServerSocket {
        val server = ServerSocket()
        try {
            server.reuseAddress = true
            server.bind(InetSocketAddress(port))
            return server
        } catch (e: java.io.IOException) {
            server.close()
            throw e
        }
    }

    /**
     * Opens a WebSocket to [url], or returns null (nothing connected, [listener] never called) when
     * the URL is refused or malformed. A [readTimeout] of zero waits for ever.
     */
    fun openWebSocket(
        url: String,
        listener: WebSocketListener,
        connectTimeout: Duration,
        readTimeout: Duration = Duration.ZERO,
    ): WebSocket? {
        if (!allows(url)) return null
        val request = runCatching { Request.Builder().url(url).build() }.getOrNull() ?: return null
        return connect(request, listener, connectTimeout, readTimeout)
    }

    /** The checked part of [openWebSocket] left out, so tests can reach a loopback server. */
    internal fun connect(
        request: Request,
        listener: WebSocketListener,
        connectTimeout: Duration,
        readTimeout: Duration,
    ): WebSocket {
        val budget = ReceiveBudget()
        return webSocketClient(connectTimeout, readTimeout, budget)
            .newWebSocket(request, BudgetResettingListener(budget, listener))
    }

    private companion object {
        val SCHEMES = listOf("ws", "wss", "http", "https")
        val TLS_SCHEMES = setOf("wss", "https")
        const val SCHEME_SEPARATOR = 3 // "://"
        const val AUTHORITY_END = "/?#"
    }
}

/** Strips the permessage-deflate offer and refuses a server that answers with an extension. */
private object NoCompressionInterceptor : okhttp3.Interceptor {
    private const val EXTENSIONS = "Sec-WebSocket-Extensions"

    override fun intercept(chain: okhttp3.Interceptor.Chain): okhttp3.Response {
        val response = chain.proceed(chain.request().newBuilder().removeHeader(EXTENSIONS).build())
        if (response.header(EXTENSIONS) != null) {
            response.close()
            throw java.io.IOException("websocket extension refused")
        }
        return response
    }
}

/**
 * Where [GuardedConnections.openSocket] connects; [tls] wraps the connection in TLS, [pin] is the
 * pinned leaf of the destination, and [timeout] bounds the connect and the handshake.
 */
class SocketTarget(
    val host: String,
    val port: Int,
    val tls: Boolean,
    val pin: CertificatePin?,
    val timeout: Duration,
)

/** What [GuardedConnections.postJson] sends and how long the whole call may take. */
class JsonPost(val url: HttpUrl, val json: String, val timeout: Duration)

/**
 * A socket factory whose sockets count what they read against [budget]. OkHttp only calls the
 * no-argument [createSocket]; under TLS it layers SSL on top of that socket, so the count is of the
 * encrypted bytes, which differ from the plaintext by a small overhead only.
 */
internal class CountingSocketFactory(private val budget: ReceiveBudget) : SocketFactory() {
    override fun createSocket(): Socket =
        object : Socket() {
            override fun getInputStream(): InputStream =
                object : FilterInputStream(super.getInputStream()) {
                    override fun read(): Int = `in`.read().also { if (it >= 0) budget.add(1) }

                    override fun read(b: ByteArray, off: Int, len: Int): Int =
                        `in`.read(b, off, len).also { budget.add(it) }
                }
        }

    override fun createSocket(host: String, port: Int): Socket = unsupported()

    override fun createSocket(host: String, port: Int, local: InetAddress, localPort: Int) =
        unsupported()

    override fun createSocket(host: InetAddress, port: Int): Socket = unsupported()

    override fun createSocket(
        address: InetAddress,
        port: Int,
        local: InetAddress,
        localPort: Int,
    ): Socket = unsupported()

    private fun unsupported(): Nothing = throw UnsupportedOperationException("connect it yourself")
}
