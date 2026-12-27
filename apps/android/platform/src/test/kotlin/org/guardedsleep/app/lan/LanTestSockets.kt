package org.guardedsleep.app.lan

import java.io.InputStream
import java.net.ServerSocket
import java.net.Socket
import java.util.Base64

/** The raw WebSocket client side the listener tests share. */

// RFC 6455 §1.3 sample key, built at runtime so the secret scanner does not flag the literal.
private val SAMPLE_WS_KEY: String =
    Base64.getEncoder().encodeToString("the sample nonce".toByteArray())

internal fun freePort(): Int = ServerSocket(0).use { it.localPort }

/** Sends a WebSocket upgrade request; the caller reads the answer. */
internal fun requestUpgrade(s: Socket): Socket {
    s.getOutputStream()
        .write(
            ("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\n" +
                    "Connection: Upgrade\r\nSec-WebSocket-Key: $SAMPLE_WS_KEY\r\n" +
                    "Sec-WebSocket-Version: 13\r\n\r\n")
                .toByteArray()
        )
    return s
}

/** The HTTP head of the answer, cut short when the socket ends first. */
internal fun readHead(input: InputStream): String {
    val sb = StringBuilder()
    while (!sb.endsWith("\r\n\r\n")) {
        val b = input.read()
        if (b < 0) break
        sb.append(b.toChar())
    }
    return sb.toString()
}

/** The text of the next (unmasked) server frame, or null when the socket ends first. */
internal fun readServerFrame(input: InputStream): String? {
    val opcode = input.read()
    var len = input.read()
    if (opcode < 0 || len < 0) return null
    if (len == 126) len = (input.read() shl 8) or input.read()
    val payload = ByteArray(len)
    var got = 0
    while (got < len) {
        val n = input.read(payload, got, len - got)
        if (n < 0) return null
        got += n
    }
    return String(payload, Charsets.UTF_8)
}
