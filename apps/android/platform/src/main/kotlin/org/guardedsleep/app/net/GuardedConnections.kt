package org.guardedsleep.app.net

import java.util.concurrent.TimeUnit
import kotlin.time.Duration
import okhttp3.OkHttpClient
import okhttp3.Request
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
class GuardedConnections {
    // No redirects: a `wss://` or private `ws://` answer must not send us to a cleartext address
    // that this check never saw.
    private val base: OkHttpClient =
        OkHttpClient.Builder().followRedirects(false).followSslRedirects(false).build()

    /** True when a connection to [url] is allowed; never resolves a name. */
    fun allows(url: String): Boolean {
        val scheme = SCHEMES.firstOrNull { url.startsWith("$it://") } ?: return false
        val authority =
            url.substring(scheme.length + SCHEME_SEPARATOR).takeWhile { it !in AUTHORITY_END }
        val host = hostOf(authority) ?: return false
        return scheme in TLS_SCHEMES || PrivateAddressCheck.isPrivateLiteral(host)
    }

    /**
     * The host of an authority (bracketed for IPv6), or null when the authority is not plain
     * `host[:port]`: no user info, backslash, blank or control character, and a decimal port.
     */
    private fun hostOf(authority: String): String? {
        val plain =
            authority.isNotEmpty() && authority.all { it.code in PRINTABLE && it !in FORBIDDEN }
        val hostEnd =
            if (authority.startsWith("[")) authority.indexOf(']') + 1 else colonOrEnd(authority)
        val host = authority.substring(0, maxOf(hostEnd, 0))
        val portPart = authority.substring(maxOf(hostEnd, 0))
        val portOk = portPart.isEmpty() || (portPart.startsWith(":") && isPort(portPart.drop(1)))
        return host.takeIf { plain && hostEnd > 0 && portOk }
    }

    private fun colonOrEnd(authority: String): Int =
        authority.indexOf(':').takeIf { it >= 0 } ?: authority.length

    private fun isPort(text: String): Boolean =
        text.length in 1..PORT_DIGITS && text.all { it in '0'..'9' } && text.toInt() <= MAX_PORT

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
        val client =
            base
                .newBuilder()
                .connectTimeout(connectTimeout.inWholeMilliseconds, TimeUnit.MILLISECONDS)
                .readTimeout(readTimeout.inWholeMilliseconds, TimeUnit.MILLISECONDS)
                .build()
        return client.newWebSocket(request, listener)
    }

    private companion object {
        val SCHEMES = listOf("ws", "wss", "http", "https")
        val TLS_SCHEMES = setOf("wss", "https")
        const val SCHEME_SEPARATOR = 3 // "://"
        const val AUTHORITY_END = "/?#"
        const val FORBIDDEN = "@\\"
        val PRINTABLE = 0x21..0x7e
        const val PORT_DIGITS = 5
        const val MAX_PORT = 65535
    }
}
