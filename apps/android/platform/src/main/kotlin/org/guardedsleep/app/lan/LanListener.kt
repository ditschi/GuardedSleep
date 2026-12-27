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
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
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

    /** The address last given out, and every one of this process: a stale own one opens no socket. */
    private var current: LanEndpoint? = null
    private val given = mutableSetOf<LanEndpoint>()

    @Synchronized
    override fun open(): LanAddress? {
        val address = bound()
        current = address?.let { LanEndpoint.of(it.wsUrl) }
        current?.let { given += it }
        return address
    }

    override fun babySignaling(network: SignalingFactory): SignalingFactory =
        OwnListenerSignaling(this, network)

    /** The connection inside the process for an own [url]; null for any other address. */
    @Synchronized
    internal fun ownTransport(url: String, listener: SignalingListener): SignalingTransport? {
        val own = LanEndpoint.of(url)?.takeIf { it in given } ?: return null
        return OwnConnection(session?.takeIf { own == current }, listener)
    }

    private fun bound(): LanAddress? {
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
        current = null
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
) : RelayPort {
    private val conns = ConcurrentHashMap<Long, RelayPeer>()
    private val order = RelayOrder(::deliver)
    private val ids = AtomicLong()
    private val pools =
        SlotPools(MAX_AUTHENTICATED, MAX_PER_PEER, MAX_PRE_AUTH, MAX_PRE_AUTH_PER_SOURCE)

    // The relay has room for these beside one seat per key for the connections inside the process
    // (`lan_relay.rs`), so the limit on the network is held here.
    private val networkSeats = Semaphore(MAX_NETWORK)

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
                runCatching { order.run { relay.onTick(clock().toULong()) } }
                conns.values.forEach { it.closeIfOverdue(clock()) }
            },
            TICK_MS,
            TICK_MS,
            TimeUnit.MILLISECONDS,
        )
    }

    /** Drops the key of [handle] and closes the sockets that were admitted under it. */
    fun revoke(handle: String) = order.run { relay.unregister(handle) }

    fun stop() {
        stopped = true
        ticker.shutdownNow()
        runCatching { server.close() }
        conns.values.forEach { it.drop() }
        conns.clear()
    }

    override fun newId(): Long = ids.incrementAndGet()

    // Each connection inside the process is a client of its own: the baby's links of one listener
    // must not share the relay's per-client cap and attempt budget.
    override fun connect(id: Long, peer: RelayPeer): Boolean {
        conns[id] = peer
        // Checked after the insert, as in [admit].
        if (stopped) {
            conns.remove(id)
            return false
        }
        val client = nextClient.incrementAndGet().toULong()
        order.run { relay.onConnect(id.toULong(), client, clock().toULong()) }
        return true
    }

    override fun frame(id: Long, text: String) = order.run {
        relay.onFrame(id.toULong(), text, clock().toULong())
    }

    override fun pong(id: Long) = relay.onPong(id.toULong())

    override fun disconnect(id: Long) {
        conns.remove(id)
        runCatching { order.run { relay.onClose(id.toULong()) } }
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
     * Refuses a peer outside the private ranges before reading a byte. A new socket enters the
     * pre-auth pool; when the pool or its source's share is full, the oldest pre-auth socket goes
     * instead of the new one (a flood cannot keep the real parent out). Authenticated links live in
     * their own pool and are never evicted by this.
     */
    private fun admit(socket: Socket) {
        val peer = socket.inetAddress?.hostAddress.orEmpty()
        val acceptedAt = clock()
        if (!peerAllowed(peer)) {
            runCatching { socket.close() }
            return
        }
        val id = ids.incrementAndGet()
        val conn = LanConnection(socket, clock)
        conns[id] = conn
        val source = sourceOf(socket.inetAddress)
        pools.enter(id, source).forEach { conns.remove(it)?.drop() }
        // Checked after the insert: stop() either closes this connection or is seen here.
        if (stopped) {
            conns.remove(id)
            conn.close()
            pools.leave(id)
            return
        }
        daemon({ serve(id, conn, peer, acceptedAt) }, "lan-conn").start()
    }

    private fun serve(id: Long, conn: LanConnection, peer: String, acceptedAt: Long) {
        var seated = false
        try {
            if (!conn.handshake(clock)) return
            // The 5 s admission limit counts from the accept, not from the finished upgrade.
            val client = clientIds.computeIfAbsent(peer) { nextClient.incrementAndGet().toULong() }
            seated = networkSeats.tryAcquire()
            if (seated) {
                order.run { relay.onConnect(id.toULong(), client, acceptedAt.toULong()) }
            } else {
                conn.closeWith(CLOSE_POLICY, "server full")
            }
            readFrames(id, conn)
        } catch (_: IOException) {
            // The peer went away; the relay learns it below.
        } finally {
            conns.remove(id)
            conn.close()
            pools.leave(id)
            runCatching { order.run { relay.onClose(id.toULong()) } }
            // After the relay let go, so it never holds more sockets than there are seats.
            if (seated) networkSeats.release()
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
        var full = false
        order.run {
            val effects = relay.onFrame(id.toULong(), decoded, clock().toULong())
            // Only the relay's own word moves a socket to the authenticated pool: a frame that
            // merely drew no close (an error frame for a stray `signal`, say) proves nothing.
            full = relay.isAdmitted(id.toULong()) && !pools.promote(id)
            if (full) emptyList() else effects
        }
        if (full) conn.closeWith(CLOSE_NORMAL, "")
        return !full
    }

    private fun strictUtf8(bytes: ByteArray): String? = runCatching {
        Charsets.UTF_8.newDecoder()
            .onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT)
            .decode(ByteBuffer.wrap(bytes))
            .toString()
    }
        .getOrNull()

    /** One effect of the relay; a connection that is gone is skipped. Only enqueues. */
    private fun deliver(effect: LanRelayEffect) {
        when (effect) {
            is LanRelayEffect.Send -> conns[effect.conn.toLong()]?.deliver(effect.text)
            is LanRelayEffect.Ping -> conns[effect.conn.toLong()]?.ping()
            is LanRelayEffect.Close ->
                conns[effect.conn.toLong()]?.closeWith(effect.code.toInt(), effect.reason)
        }
    }

    private companion object {
        const val TICK_MS = 1_000L
        const val MAX_NETWORK = 8
        const val MAX_AUTHENTICATED = 8
        const val MAX_PER_PEER = 4
        const val MAX_PRE_AUTH = 8
        const val MAX_PRE_AUTH_PER_SOURCE = 2
        const val ACCEPT_BACKOFF_MS = 100L
        const val CLOSE_NORMAL = 1000
        const val CLOSE_POLICY = 1008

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
) : RelayPeer {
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

    fun send(opcode: Int, payload: ByteArray) {
        enqueue(WsCodec.encode(opcode, payload))
    }

    override fun deliver(text: String) = send(WsCodec.TEXT, text.toByteArray())

    override fun ping() = send(WsCodec.PING, ByteArray(0))

    override fun drop() = close()

    /** A close frame once the queue before it is written, then the socket. */
    override fun closeWith(code: Int, reason: String) {
        hardCloseAt = clock() + CLOSE_GRACE_MS
        if (enqueue(WsCodec.encode(WsCodec.CLOSE, WsCodec.closePayload(code, reason)))) {
            queue.add(CloseAfter)
        }
    }

    /**
     * Called by the ticker: a close that is still queued [CLOSE_GRACE_MS] after [closeWith] means
     * the peer stopped reading, so the socket closes now (this also frees the blocked writer).
     */
    override fun closeIfOverdue(now: Long) {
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

/**
 * The source of a peer for the per-source cap: an IPv4 address as is, an IPv6 address by its /64,
 * because one host owns a whole /64 and would otherwise get a source per socket.
 */
internal fun sourceOf(address: java.net.InetAddress?): String =
    when (address) {
        null -> ""
        is java.net.Inet6Address ->
            address.address.take(IPV6_PREFIX_BYTES).joinToString("") { "%02x".format(it) } + "/64"
        else -> address.hostAddress.orEmpty()
    }

private const val IPV6_PREFIX_BYTES = 8

/**
 * The listener's two socket pools (`offline-lan`): sockets that have not yet answered the admission
 * challenge, and authenticated links. A full pre-auth pool evicts its oldest socket (or the oldest
 * of the same source when that source is over its share), so a client with two addresses cannot
 * hold every slot while the real parent is refused. Authenticated links are counted apart and never
 * evicted here.
 */
internal class SlotPools(
    private val maxAuthenticated: Int,
    private val maxAuthenticatedPerSource: Int,
    private val maxPreAuth: Int,
    private val maxPreAuthPerSource: Int,
) {
    private val lock = Any()

    /** Insertion order is age order; id to source. */
    private val preAuth = LinkedHashMap<Long, String>()
    private val authenticated = HashMap<Long, String>()

    /** Registers [id] as pre-auth; returns the ids that were evicted to make room. */
    fun enter(id: Long, source: String): List<Long> =
        synchronized(lock) {
            val evicted = mutableListOf<Long>()
            while (preAuth.values.count { it == source } >= maxPreAuthPerSource) {
                evicted +=
                    preAuth.entries.first { it.value == source }.key.also { preAuth.remove(it) }
            }
            while (preAuth.size >= maxPreAuth) {
                evicted += preAuth.keys.first().also { preAuth.remove(it) }
            }
            preAuth[id] = source
            evicted
        }

    /** Moves [id] to the authenticated pool; false when it is full (or the id was evicted). */
    fun promote(id: Long): Boolean =
        synchronized(lock) {
            val source = preAuth[id] ?: return authenticated.containsKey(id)
            val full =
                authenticated.size >= maxAuthenticated ||
                    authenticated.values.count { it == source } >= maxAuthenticatedPerSource
            preAuth.remove(id)
            if (!full) authenticated[id] = source
            !full
        }

    fun leave(id: Long) {
        synchronized(lock) {
            preAuth.remove(id)
            authenticated.remove(id)
        }
    }
}
