package org.guardedsleep.app.lan

import java.io.InputStream
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.signaling.SignalingFrame
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
import org.guardedsleep.app.signaling.SignalingUrl
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The baby unit inside the process and a real parent client on the real loopback listener. */
class OwnListenerSignalingTest {
    private val psk = ByteArray(32) { (7 + it).toByte() }
    @Volatile private var host = "127.0.0.1"
    private val listener =
        LanListener(
            connections = GuardedConnections(),
            defaultPort = freePort(),
            fallbackPort = freePort(),
            peerAllowed = { true },
            hostAddress = { host },
        )
    private val network = RecordingNetwork()
    private val factory = listener.babySignaling(network)
    private val sockets = mutableListOf<Socket>()

    @After
    fun tearDown() {
        sockets.forEach { it.close() }
        listener.close()
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun theBabyInsideTheProcessAndARealParentMeetOnTheListener() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        baby.admit()

        val parent = parent(address.port)
        val input = parent.getInputStream()
        val nonce = field(checkNotNull(readFrame(input)), "nonce")
        writeFrame(parent, admit("parent", nonce))
        assertTrue("the parent is welcomed", checkNotNull(readFrame(input)).contains("welcome"))

        writeFrame(parent, """{"type":"signal","payload":{"from":"parent"}}""")
        val atBaby = baby.awaitFrame("signal")
        assertTrue("the parent's signal reaches the baby: $atBaby", atBaby.contains("parent"))
        assertTrue(baby.transport.send(SignalingFrame(SIGNAL_FROM_BABY)))
        var atParent = checkNotNull(readFrame(input))
        while (!atParent.contains("\"signal\"")) atParent = checkNotNull(readFrame(input))
        assertTrue("the baby's signal reaches the parent: $atParent", atParent.contains("baby"))
        assertEquals("no socket for the own address", emptyList<String>(), network.urls)
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun callbacksNeverRunInsideTheCallersCall() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        baby.admit()
        assertNotNull(baby.threads.firstOrNull())
        assertTrue(
            "no callback on the thread that called open or send",
            baby.threads.none { it === Thread.currentThread() },
        )
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun socketsFromTheNetworkCannotEvictTheBabysOwnConnection() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        val nonce = field(baby.awaitFrame("challenge"), "nonce")
        listOf("127.0.0.2", "127.0.0.3", "127.0.0.4", "127.0.0.5").forEach { ip ->
            repeat(3) { parent(address.port, ip) }
        }
        assertTrue(baby.transport.send(SignalingFrame(admit("baby", nonce))))
        baby.awaitFrame("welcome")
    }

    // spec: offline-lan/own-listener-stops
    @Test
    fun closingTheListenerClosesTheBabysConnection() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        baby.admit()
        listener.close()
        assertTrue("the baby hears it is closed", baby.awaitClosed())
    }

    // spec: offline-lan/own-listener-stops
    @Test
    fun aStaleOwnAddressReportsClosedAndNeverOpensASocket() {
        val address = openRegistered()
        listener.close()
        val baby = Member(urlOf(address))
        assertTrue("closed", baby.awaitClosed())
        assertEquals(emptyList<String>(), network.urls)
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun theBabyLinksOfEveryKeyTheRelayTakesJoinAtOnce() {
        val address = checkNotNull(listener.open())
        val babies = registeredBabies(address)
        val keys = babies.map { it.second }
        // All of them are connected and unadmitted before the first answers.
        val nonces = babies.map { (baby, _) -> field(baby.awaitFrame("challenge"), "nonce") }
        babies.zip(nonces).forEach { (baby, nonce) ->
            assertTrue(baby.first.transport.send(SignalingFrame(admit("baby", nonce, baby.second))))
        }
        babies.forEach { (baby, _) -> baby.awaitFrame("welcome") }
        // A parent per connected link still gets in beside them.
        listOf(keys.first(), keys.last()).forEach { key ->
            val parent = parent(address.port)
            val input = parent.getInputStream()
            val nonce = field(checkNotNull(readFrame(input)), "nonce")
            writeFrame(parent, admit("parent", nonce, key))
            assertTrue(checkNotNull(readFrame(input)).contains("welcome"))
        }
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun ownConnectionsTakeNoSeatFromTheNetworksEight() {
        val address = checkNotNull(listener.open())
        val babies = registeredBabies(address)
        babies.forEach { (baby, key) -> baby.admit(key) }
        // Four admitted parents and four silent sockets: eight from the network.
        val admitted =
            babies.take(4).mapIndexed { i, (_, key) ->
                val parent = parent(address.port, "127.0.0.${2 + i / 2}", upgraded = true)
                val input = parent.getInputStream()
                val nonce = field(checkNotNull(readFrame(input)), "nonce")
                writeFrame(parent, admit("parent", nonce, key))
                assertTrue(checkNotNull(readFrame(input)).contains("welcome"))
                parent
            }
        (0 until 4).forEach { i ->
            val first = firstFrame(address.port, "127.0.0.${4 + i / 2}")
            assertTrue("a challenge: $first", first.contains("\"challenge\""))
        }
        val ninth = firstFrame(address.port, "127.0.0.6")
        assertTrue("refused: $ninth", ninth.contains("server full"))
        // A seat that is given back is taken again; the listener sees the leave a moment later.
        admitted.first().close()
        val again =
            (1..30).any {
                Thread.sleep(100)
                firstFrame(address.port, "127.0.0.7").contains("\"challenge\"")
            }
        assertTrue("a challenge after a leave", again)
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun aFloodOfUnauthenticatedSocketsNeverKeepsAnOwnConnectionOut() {
        val address = openRegistered()
        listOf("127.0.0.2", "127.0.0.3", "127.0.0.4", "127.0.0.5").forEach { ip ->
            repeat(2) { firstFrame(address.port, ip) }
        }
        Member(urlOf(address)).admit()
    }

    @Test
    fun anOverflowEndsWithOneClosedAndNoThreadLeft() {
        val before = ownThreads()
        val port = FloodingPort()
        val closed = AtomicInteger()
        val release = CountDownLatch(1)
        val done = CountDownLatch(1)
        val connection =
            OwnConnection(
                port,
                object : SignalingListener {
                    override fun onOpened() {
                        release.await(WAIT_S, TimeUnit.SECONDS)
                    }

                    override fun onMessage(frame: SignalingFrame) = Unit

                    override fun onClosed() {
                        closed.incrementAndGet()
                        done.countDown()
                    }
                },
            )
        connection.open()
        val started = ownThreads() - before
        repeat(200) { connection.deliver("x") }
        release.countDown()
        assertTrue("closed", done.await(WAIT_S, TimeUnit.SECONDS))
        connection.close()
        started.forEach { it.join(WAIT_S * 1000) }
        assertEquals("no thread left", emptyList<Thread>(), started.filter { it.isAlive })
        assertEquals(1, closed.get())
        assertEquals(1, port.disconnects.get())
    }

    // spec: offline-lan/own-listener-stops
    @Test
    fun forgettingThePairingClosesItsOwnConnection() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        baby.admit()
        listener.unregister("pairing-1")
        assertTrue("the baby hears it is closed", baby.awaitClosed())
    }

    @Test
    fun ourOwnCloseReportsNothing() {
        val address = openRegistered()
        val baby = Member(urlOf(address))
        baby.admit()
        baby.transport.close()
        assertFalse(baby.transport.send(SignalingFrame(SIGNAL_FROM_BABY)))
        listener.close()
        assertFalse("no onClosed after close()", baby.awaitClosed())
    }

    // spec: offline-lan/own-listener-moves-to-a-new-address
    @Test
    fun anOwnAddressThatMovedReportsClosedAndNeverOpensASocket() {
        val old = openRegistered()
        host = "127.0.0.9"
        val moved = checkNotNull(listener.open())
        val stale = Member(urlOf(old))
        assertTrue("closed", stale.awaitClosed())
        Member(urlOf(moved)).admit()
        assertEquals(emptyList<String>(), network.urls)
    }

    @Test
    fun everyOtherAddressGoesToTheNetworkFactory() {
        openRegistered()
        Member("wss://signal.example")
        assertEquals(listOf("wss://signal.example"), network.urls)
        assertNotEquals(emptyList<String>(), network.urls)
    }

    /** A baby link per admission key the relay takes, each with its own key. */
    private fun registeredBabies(address: LanAddress): List<Pair<Member, ByteArray>> {
        val keys = (1..MAX_KEYS).map { n -> ByteArray(32) { (n * 3 + it).toByte() } }
        keys.forEachIndexed { i, key -> listener.register("pairing-${i + 1}", key) }
        return keys.map { Member(urlOf(address)) to it }
    }

    /** The first frame a new network socket from [from] gets. */
    private fun firstFrame(port: Int, from: String): String =
        checkNotNull(readFrame(parent(port, from, upgraded = true).getInputStream()))

    private fun ownThreads(): Set<Thread> =
        Thread.getAllStackTraces().keys.filter { it.name == "lan-own" }.toSet()

    private class FloodingPort : RelayPort {
        val disconnects = AtomicInteger()

        override fun newId() = 1L

        override fun connect(id: Long, peer: RelayPeer) = true

        override fun frame(id: Long, text: String) = Unit

        override fun pong(id: Long) = Unit

        override fun disconnect(id: Long) {
            disconnects.incrementAndGet()
        }
    }

    private fun openRegistered(): LanAddress {
        val address = checkNotNull(listener.open()) { "a listener address" }
        listener.register("pairing-1", psk)
        return address
    }

    private fun urlOf(a: LanAddress) = "ws://${a.host}:${a.port}"

    private inner class Member(url: String) : SignalingListener {
        private val frames = LinkedBlockingQueue<String>()
        private val closed = LinkedBlockingQueue<Unit>()
        val threads = CopyOnWriteArrayList<Thread>()
        val transport: SignalingTransport =
            factory.create(SignalingUrl(url), this).also { it.open() }

        override fun onOpened() {
            threads += Thread.currentThread()
        }

        override fun onMessage(frame: SignalingFrame) {
            threads += Thread.currentThread()
            frames.add(frame.text)
        }

        override fun onClosed() {
            threads += Thread.currentThread()
            closed.add(Unit)
        }

        fun awaitFrame(type: String): String {
            while (true) {
                val next = checkNotNull(frames.poll(WAIT_S, TimeUnit.SECONDS)) { "no $type frame" }
                if (next.contains("\"$type\"")) return next
            }
        }

        fun awaitClosed() = closed.poll(WAIT_S, TimeUnit.SECONDS) != null

        fun admit(key: ByteArray = psk) {
            val nonce = field(awaitFrame("challenge"), "nonce")
            assertTrue(transport.send(SignalingFrame(admit("baby", nonce, key))))
            awaitFrame("welcome")
        }
    }

    private class RecordingNetwork : SignalingFactory {
        val urls = CopyOnWriteArrayList<String>()

        override fun create(url: SignalingUrl, listener: SignalingListener): SignalingTransport {
            urls += url.raw
            return object : SignalingTransport {
                override fun open() = Unit

                override fun send(frame: SignalingFrame) = false

                override fun close() = Unit
            }
        }
    }

    private fun field(frame: String, name: String): String =
        checkNotNull(Regex("\"$name\":\"([^\"]*)\"").find(frame)) { "no $name" }.groupValues[1]

    private fun hmac(key: ByteArray, data: ByteArray): ByteArray =
        Mac.getInstance("HmacSHA256").run {
            init(SecretKeySpec(key, "HmacSHA256"))
            doFinal(data)
        }

    /** The joiner's answer of `gs-relay-admit/2` (`specs/offline-lan`). */
    private fun admit(role: String, nonce: String, key: ByteArray = psk): String {
        val prk = hmac(ByteArray(32), key)
        val admission = hmac(prk, "guardedsleep relay admission v1".toByteArray() + byteArrayOf(1))
        val mac =
            hmac(admission, "gs-relay-admit/2|$nonce|$role".toByteArray()).joinToString("") {
                "%02x".format(it)
            }
        return """{"type":"admit","role":"$role","protocolVersion":3,"mac":"$mac"}"""
    }

    /** A network client of the listener, upgraded to a WebSocket. */
    private fun parent(
        port: Int,
        from: String = "127.0.0.1",
        upgraded: Boolean = from == "127.0.0.1",
    ): Socket {
        val s = Socket()
        sockets += s
        s.bind(InetSocketAddress(from, 0))
        s.connect(InetSocketAddress("127.0.0.1", port), 1000)
        s.soTimeout = 7000
        val key = Base64.getEncoder().encodeToString("the sample nonce".toByteArray())
        s.getOutputStream()
            .write(
                ("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\n" +
                        "Connection: Upgrade\r\nSec-WebSocket-Key: $key\r\n" +
                        "Sec-WebSocket-Version: 13\r\n\r\n")
                    .toByteArray()
            )
        if (upgraded) {
            val head = StringBuilder()
            while (!head.endsWith("\r\n\r\n")) {
                val b = s.getInputStream().read()
                check(b >= 0) { "no upgrade" }
                head.append(b.toChar())
            }
        }
        return s
    }

    /** One masked text frame (all-zero mask) of up to 65535 bytes. */
    private fun writeFrame(s: Socket, text: String) {
        val body = text.toByteArray()
        val head =
            if (body.size < 126) byteArrayOf(0x81.toByte(), (0x80 or body.size).toByte())
            else
                byteArrayOf(
                    0x81.toByte(),
                    (0x80 or 126).toByte(),
                    (body.size shr 8).toByte(),
                    body.size.toByte(),
                )
        s.getOutputStream().write(head + ByteArray(4) + body)
    }

    /** The text of the next server frame, or null when the socket ends. */
    private fun readFrame(input: InputStream): String? {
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

    private fun freePort(): Int = ServerSocket(0).use { it.localPort }

    private companion object {
        const val WAIT_S = 3L
        /** The admission keys of the LAN relay (`lan_relay.rs`). */
        const val MAX_KEYS = 11
        const val SIGNAL_FROM_BABY = """{"type":"signal","payload":{"from":"baby"}}"""
    }
}
