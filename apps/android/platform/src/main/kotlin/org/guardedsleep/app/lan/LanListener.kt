// aihealth: disable=primitive_obsession -- ports, byte counts and socket ids are the socket layer's
// integers; the relay effects use ULong ids
package org.guardedsleep.app.lan

import java.io.IOException
import java.io.InputStream
import java.net.Socket
import java.nio.ByteBuffer
import java.nio.charset.CodingErrorAction
import java.security.SecureRandom
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import org.guardedsleep.app.net.GuardedConnections
import uniffi.guardedsleep_core.LanRelay
import uniffi.guardedsleep_core.LanRelayEffect

/**
 * The baby's LAN signaling listener (`add-offline-lan` 2.1): sockets, a minimal WebSocket server
 * and a clock tick. Everything that decides (admission challenge, rooms, the 5 s limit, caps) is
 * the sans-IO relay of the core behind [LanRelay]; this class only moves bytes and applies the
 * relay's effects in order. It binds only between [open] and [close] (AGENTS.md section 7.8).
 */
class LanListener(
    private val connections: GuardedConnections,
    val defaultPort: Int,
    val fallbackPort: Int,
    val peerAllowed: (String) -> Boolean,
    val hostAddress: () -> String?,
    private val advertiser: LanAdvertiser = LanAdvertiser.None,
    private val locks: LanLocks = LanLocks.None,
    private val browser: LanBrowser = LanBrowser.None,
    private val clock: () -> Long = { System.nanoTime() / NANOS_PER_MS },
) : LanHost {
    private val random = SecureRandom()
    private var session: Session? = null

    @Synchronized
    override fun open(): LanAddress? {
        session?.let {
            // The socket stays bound on every interface; only the host we name can change.
            return hostAddress()?.let { host -> LanAddress(host, it.address.port) }
        }
        val host = hostAddress() ?: return null
        locks.acquire()
        val server = bind(defaultPort) ?: bind(fallbackPort)
        if (server == null) {
            locks.release()
            return null
        }
        val address = LanAddress(host, server.localPort)
        val seed = ByteArray(SEED_BYTES).also { random.nextBytes(it) }
        val opened = Session(address, server, LanRelay(seed), clock, peerAllowed)
        session = opened
        opened.start()
        // Advertising is best effort: a failure must not undo the listener.
        runCatching { advertiser.start(freshName(), address.port) }
        return address
    }

    @Synchronized
    override fun register(handle: String, psk: ByteArray) {
        runCatching { session?.relay?.register(handle, psk) }
    }

    @Synchronized
    override fun unregister(handle: String) {
        session?.revoke(handle)
    }

    @Synchronized
    override fun close() {
        val closing = session ?: return
        session = null
        advertiser.stop()
        closing.stop()
        locks.release()
    }

    /**
     * Reports each private address found once, at most [MAX_CANDIDATES] per browse: a rogue
     * advertiser cannot flood the core (spec "Discovery limits and residual exposure"). Retries and
     * rotation are the core's.
     */
    @Synchronized
    override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) {
        browser.stop()
        locks.acquireMulticast()
        val seen = ConcurrentHashMap.newKeySet<LanAddress>()
        browser.start(
            { found ->
                val fresh = peerAllowed(found.host) && seen.size < MAX_CANDIDATES && seen.add(found)
                if (fresh) onFound(found)
            },
            onFailed,
        )
    }

    @Synchronized
    override fun stopBrowse() {
        browser.stop()
        locks.releaseMulticast()
    }

    private fun bind(port: Int) = runCatching { connections.listen(port) }.getOrNull()

    /** A fresh random service name per opening: nothing derived from the PSK or the device. */
    private fun freshName(): String =
        ByteArray(NAME_BYTES).also { random.nextBytes(it) }.joinToString("") { "%02x".format(it) }

    companion object {
        /** The documented LAN port of a baby; the invite and the server bridge know it. */
        const val DEFAULT_PORT = 8787

        /** Used when [DEFAULT_PORT] is taken; the server bridge accepts it too. */
        const val FALLBACK_PORT = 8789

        /** Distinct addresses reported per browse; a rogue advertiser stops at this many. */
        const val MAX_CANDIDATES = 16

        private const val SEED_BYTES = 32
        private const val NAME_BYTES = 8
        private const val NANOS_PER_MS = 1_000_000L
    }
}

/** One open period: the server socket, its relay and the threads serving them. */
private class Session(
    val address: LanAddress,
    private val server: java.net.ServerSocket,
    val relay: LanRelay,
    private val clock: () -> Long,
    private val peerAllowed: (String) -> Boolean,
) {
    private val conns = ConcurrentHashMap<Long, LanConnection>()
    private val ids = AtomicLong()
    private val active = AtomicInteger()
    private val perPeer = ConcurrentHashMap<String, Int>()

    // A sequential id per peer address replaces String.hashCode(): no collisions, and the relay
    // never sees an address-derived value.
    private val clientIds = ConcurrentHashMap<String, ULong>()
    private val nextClient = AtomicLong()
    // Set before the sockets close: an accept that wins the race against close() must not serve.
    @Volatile private var stopped = false
    private val ticker: ScheduledExecutorService = Executors.newSingleThreadScheduledExecutor { r ->
        daemon(r, "lan-tick")
    }

    fun start() {
        daemon(::acceptLoop, "lan-accept").start()
        ticker.scheduleWithFixedDelay(
            {
                runCatching { apply(relay.onTick(clock().toULong())) }
                conns.values.forEach { it.closeIfOverdue(clock()) }
            },
            TICK_MS,
            TICK_MS,
            TimeUnit.MILLISECONDS,
        )
    }

    /** Drops the key of [handle] and closes the sockets that were admitted under it. */
    fun revoke(handle: String) = apply(relay.unregister(handle))

    fun stop() {
        stopped = true
        ticker.shutdownNow()
        runCatching { server.close() }
        conns.values.forEach { it.close() }
        conns.clear()
    }

    private fun acceptLoop() {
        while (!server.isClosed) {
            val socket = runCatching { server.accept() }.getOrNull()
            if (socket == null) {
                // A closed server ends the loop; a repeated error must not spin.
                if (!server.isClosed) Thread.sleep(ACCEPT_BACKOFF_MS)
                continue
            }
            admit(socket)
        }
    }

    /**
     * Refuses a peer outside the private ranges before reading a byte, a fifth socket of one peer
     * and any ninth socket.
     */
    private fun admit(socket: Socket) {
        val peer = socket.inetAddress?.hostAddress.orEmpty()
        val acceptedAt = clock()
        if (!peerAllowed(peer) || !reserve(peer)) {
            runCatching { socket.close() }
            return
        }
        val id = ids.incrementAndGet()
        val conn = LanConnection(socket, clock)
        conns[id] = conn
        // Checked after the insert: stop() either closes this connection or is seen here.
        if (stopped) {
            conns.remove(id)
            conn.close()
            release(peer)
            return
        }
        daemon({ serve(id, conn, peer, acceptedAt) }, "lan-conn").start()
    }

    /** Takes a global and a per-peer slot; false (nothing held) when either cap is reached. */
    private fun reserve(peer: String): Boolean {
        if (active.incrementAndGet() > MAX_SOCKETS) {
            active.decrementAndGet()
            return false
        }
        if (perPeer.merge(peer, 1, Int::plus) as Int > MAX_PER_PEER) {
            release(peer)
            return false
        }
        return true
    }

    private fun release(peer: String) {
        perPeer.compute(peer) { _, n -> if (n == null || n <= 1) null else n - 1 }
        active.decrementAndGet()
    }

    private fun serve(id: Long, conn: LanConnection, peer: String, acceptedAt: Long) {
        try {
            if (!conn.handshake(clock)) return
            // The 5 s admission limit counts from the accept, not from the finished upgrade.
            val client = clientIds.computeIfAbsent(peer) { nextClient.incrementAndGet().toULong() }
            apply(relay.onConnect(id.toULong(), client, acceptedAt.toULong()))
            readFrames(id, conn)
        } catch (_: IOException) {
            // The peer went away; the relay learns it below.
        } finally {
            conns.remove(id)
            conn.close()
            release(peer)
            runCatching { apply(relay.onClose(id.toULong())) }
        }
    }

    private fun readFrames(id: Long, conn: LanConnection) {
        while (true) {
            when (val read = WsCodec.read(conn.input)) {
                WsRead.End -> return
                is WsRead.Violation -> return conn.closeWith(read.code, "")
                is WsRead.Frame -> if (!onFrame(id, conn, read)) return
            }
        }
    }

    /** False when the connection is over. */
    private fun onFrame(id: Long, conn: LanConnection, frame: WsRead.Frame): Boolean =
        when (frame.opcode) {
            WsCodec.TEXT -> text(id, conn, frame.payload)
            WsCodec.PING -> true.also { conn.send(WsCodec.PONG, frame.payload) }
            WsCodec.PONG -> true.also { relay.onPong(id.toULong()) }
            else -> false.also { conn.closeWith(CLOSE_NORMAL, "") }
        }

    private fun text(id: Long, conn: LanConnection, payload: ByteArray): Boolean {
        val decoded = strictUtf8(payload)
        if (decoded == null) {
            conn.closeWith(WsCodec.CLOSE_BAD_DATA, "")
            return false
        }
        apply(relay.onFrame(id.toULong(), decoded, clock().toULong()))
        return true
    }

    private fun strictUtf8(bytes: ByteArray): String? = runCatching {
        Charsets.UTF_8.newDecoder()
            .onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT)
            .decode(ByteBuffer.wrap(bytes))
            .toString()
    }
        .getOrNull()

    /** The relay's effects, in order; a connection that is gone is skipped. */
    private fun apply(effects: List<LanRelayEffect>) {
        for (effect in effects) {
            when (effect) {
                is LanRelayEffect.Send ->
                    conns[effect.conn.toLong()]?.send(WsCodec.TEXT, effect.text.toByteArray())
                is LanRelayEffect.Ping ->
                    conns[effect.conn.toLong()]?.send(WsCodec.PING, ByteArray(0))
                is LanRelayEffect.Close ->
                    conns[effect.conn.toLong()]?.closeWith(effect.code.toInt(), effect.reason)
            }
        }
    }

    private companion object {
        const val TICK_MS = 1_000L
        const val MAX_SOCKETS = 8
        const val MAX_PER_PEER = 4
        const val ACCEPT_BACKOFF_MS = 100L
        const val CLOSE_NORMAL = 1000

        fun daemon(r: Runnable, name: String): Thread = Thread(r, name).apply { isDaemon = true }
    }
}

/**
 * A client socket with its own outbound writer: [send] only enqueues, so a peer that stops reading
 * can neither block the relay's ticker nor other connections. A full queue closes this connection.
 */
internal class LanConnection(
    private val socket: Socket,
    private val clock: () -> Long = { System.nanoTime() / 1_000_000L },
) {
    val input: InputStream = socket.getInputStream()
    private val output = socket.getOutputStream()
    private val queue = LinkedBlockingQueue<Any>()
    private val queuedBytes = AtomicInteger()
    @Volatile private var hardCloseAt = 0L

    @Volatile private var closed = false

    init {
        Thread(::writeLoop, "lan-write").apply { isDaemon = true }.start()
    }

    /** Reads the HTTP head within 5 s and upgrades; false (socket closed) for anything else. */
    fun handshake(clock: () -> Long): Boolean {
        val deadline = clock() + HEAD_TIMEOUT_MS
        val head = readHead(deadline, clock)
        val accept = head?.let { WsCodec.acceptFor(it) }
        if (accept == null) {
            close()
            return false
        }
        socket.soTimeout = 0
        if (!write(WsCodec.upgradeResponse(accept))) {
            close()
            return false
        }
        return true
    }

    private fun readHead(deadline: Long, clock: () -> Long): String? {
        val sb = StringBuilder()
        try {
            while (!sb.endsWith("\r\n\r\n")) {
                val remaining = deadline - clock()
                if (remaining <= 0 || sb.length >= WsCodec.MAX_HEAD) return null
                socket.soTimeout = remaining.toInt()
                val b = input.read()
                if (b < 0) return null
                sb.append(b.toChar())
            }
        } catch (_: IOException) {
            return null
        }
        return sb.toString()
    }

    fun send(opcode: Int, payload: ByteArray) = enqueue(WsCodec.encode(opcode, payload))

    /** A close frame once the queue before it is written, then the socket. */
    fun closeWith(code: Int, reason: String) {
        hardCloseAt = clock() + CLOSE_GRACE_MS
        if (enqueue(WsCodec.encode(WsCodec.CLOSE, WsCodec.closePayload(code, reason)))) {
            queue.add(CloseAfter)
        }
    }

    /**
     * Called by the ticker: a close that is still queued [CLOSE_GRACE_MS] after [closeWith] means
     * the peer stopped reading, so the socket closes now (this also frees the blocked writer).
     */
    fun closeIfOverdue(now: Long) {
        val deadline = hardCloseAt
        if (deadline != 0L && now >= deadline) close()
    }

    fun close() {
        closed = true
        runCatching { socket.close() }
        queue.add(CloseAfter)
    }

    /** False when the connection is closed or the frame overflowed the bounds (and closed it). */
    private fun enqueue(bytes: ByteArray): Boolean {
        if (closed) return false
        if (
            queue.size >= MAX_QUEUED_FRAMES || queuedBytes.addAndGet(bytes.size) > MAX_QUEUED_BYTES
        ) {
            close()
            return false
        }
        queue.add(bytes)
        return true
    }

    private fun writeLoop() {
        while (!closed) {
            val item = queue.take()
            if (item !is ByteArray) break
            queuedBytes.addAndGet(-item.size)
            if (!write(item)) break
        }
        close()
    }

    /** Handshake and writer share the stream; the handshake writes before the writer has data. */
    private fun write(bytes: ByteArray): Boolean =
        try {
            synchronized(output) {
                output.write(bytes)
                output.flush()
            }
            true
        } catch (_: IOException) {
            false
        }

    private object CloseAfter

    private companion object {
        const val HEAD_TIMEOUT_MS = 5_000L
        const val CLOSE_GRACE_MS = 2_000L
        const val MAX_QUEUED_FRAMES = 64
        const val MAX_QUEUED_BYTES = 256 * 1024
    }
}
