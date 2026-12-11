package org.guardedsleep.app.signaling

import kotlin.time.Duration.Companion.seconds
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.guardedsleep.app.net.GuardedConnections

/** The address the core named in `open_mailbox` (a `ws://` or `wss://` URL); it never prints. */
@JvmInline
value class SignalingUrl(val raw: String) {
    // A user-entered relay address is PII (AGENTS.md §7.6): keep it out of logs and failures.
    override fun toString(): String = "SignalingUrl(<redacted>)"
}

/** One text frame of the mailbox protocol; the core validates and caps it. It prints its length. */
@JvmInline
value class SignalingFrame(val text: String) {
    override fun toString(): String = "SignalingFrame(${text.length} chars)"
}

/** Counts the opens of one transport, so callbacks of a replaced socket can be told apart. */
@JvmInline
private value class Generation(val raw: Int) {
    fun next() = Generation(raw + 1)
}

/** What the transport reports; callbacks arrive on network threads. */
interface SignalingListener {
    fun onOpened()

    fun onMessage(frame: SignalingFrame)

    /**
     * The socket failed or the server closed it. Not called after our own
     * [SignalingTransport.close].
     */
    fun onClosed()
}

/** One WebSocket to the signaling server; all protocol decisions live in the Rust core. */
interface SignalingTransport {
    fun open()

    fun send(frame: SignalingFrame): Boolean

    fun close()
}

fun interface SignalingFactory {
    fun create(url: SignalingUrl, listener: SignalingListener): SignalingTransport
}

class OkHttpSignalingFactory(private val connections: GuardedConnections) : SignalingFactory {
    override fun create(url: SignalingUrl, listener: SignalingListener): SignalingTransport =
        OkHttpSignalingTransport(connections, url, listener)
}

/**
 * One WebSocket to exactly the address the core named in `open_mailbox`. A failure before it opened
 * is reported once as closed; the core applies its backoff and decides whether to open this or
 * another relay mailbox. The transport never retries or tries another address.
 */
class OkHttpSignalingTransport(
    private val connections: GuardedConnections,
    private val url: SignalingUrl,
    private val listener: SignalingListener,
) : SignalingTransport {
    @Volatile private var socket: WebSocket? = null
    @Volatile private var closedByUs = false
    private val lock = Any()
    private var generation = Generation(0)

    override fun open() {
        connect(
            synchronized(lock) {
                generation = generation.next()
                generation
            }
        )
    }

    override fun send(frame: SignalingFrame): Boolean = socket?.send(frame.text) ?: false

    override fun close() {
        closedByUs = true
        synchronized(lock) { generation = generation.next() }
        socket?.close(NORMAL_CLOSURE, null)
        socket = null
    }

    private fun connect(gen: Generation) {
        if (closedByUs) return
        // A refused address (cleartext toward a non-private one) is a failure like any other.
        socket =
            connections.openWebSocket(
                url.raw,
                object : WebSocketListener() {
                    override fun onOpen(webSocket: WebSocket, response: Response) {
                        if (!current(gen)) return webSocket.cancel()
                        listener.onOpened()
                    }

                    override fun onMessage(webSocket: WebSocket, text: String) {
                        if (text.length > MAX_FRAME_CHARS) {
                            // An oversize frame is a rogue peer: close instead of passing it on.
                            webSocket.close(MESSAGE_TOO_BIG, null)
                            ended(gen)
                            synchronized(lock) { generation = generation.next() }
                        } else if (current(gen)) listener.onMessage(SignalingFrame(text))
                    }

                    override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
                        webSocket.close(NORMAL_CLOSURE, null)
                    }

                    override fun onClosed(webSocket: WebSocket, code: Int, reason: String) =
                        ended(gen)

                    override fun onFailure(
                        webSocket: WebSocket,
                        t: Throwable,
                        response: Response?,
                    ) = ended(gen)
                },
                CONNECT_TIMEOUT,
            )
        if (socket == null) ended(gen)
    }

    private fun ended(gen: Generation) {
        if (current(gen)) listener.onClosed()
    }

    private fun current(gen: Generation) = !closedByUs && synchronized(lock) { generation == gen }

    private companion object {
        val CONNECT_TIMEOUT = 8.seconds

        /** RFC 6455 status 1000. */
        const val NORMAL_CLOSURE = 1000

        /** RFC 6455 status 1009. */
        const val MESSAGE_TOO_BIG = 1009

        /** The longest mailbox frame (`signaling-mailboxes`: 64 KiB); the core caps it too. */
        const val MAX_FRAME_CHARS = 64 * 1024
    }
}
