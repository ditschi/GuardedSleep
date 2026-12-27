package org.guardedsleep.app.lan

import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.signaling.SignalingFrame
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
import org.guardedsleep.app.signaling.SignalingUrl

/**
 * The baby unit's signaling factory (`baby-joins-own-listener` D1): an address its own listener
 * gave out is joined inside the process (a socket to it would be refused, and a stale one must not
 * reach whoever has that address now); every other address goes to [network]. Only for a baby: a
 * parent may meet another baby on an address this phone once had.
 */
internal class OwnListenerSignaling(
    private val lan: LanListener,
    private val network: SignalingFactory,
) : SignalingFactory {
    override fun create(url: SignalingUrl, listener: SignalingListener): SignalingTransport =
        lan.ownTransport(url.raw, listener) ?: network.create(url, listener)
}

/** The bounds of one connection's queue, whether it is a socket or inside this process. */
internal const val MAX_QUEUED_FRAMES = 64
internal const val MAX_QUEUED_BYTES = 256 * 1024

/** A connection as the listener's relay sees it: a network socket or the baby in this process. */
internal interface RelayPeer {
    fun deliver(text: String)

    fun ping()

    /** The relay closes this connection. */
    fun closeWith(code: Int, reason: String)

    /** The listener stops. */
    fun drop()

    /** Called every tick. */
    fun closeIfOverdue(now: Long) = Unit
}

/** What a connection inside the process needs from one open period of the listener. */
internal interface RelayPort {
    fun newId(): Long

    /** False once the listener has stopped. */
    fun connect(id: Long, peer: RelayPeer): Boolean

    fun frame(id: Long, text: String)

    fun pong(id: Long)

    fun disconnect(id: Long)
}

/**
 * The baby's own connection to its relay. It takes no socket slot and no network peer can evict it;
 * the relay treats it like any joiner, admission challenge included. Callbacks run in order on a
 * thread of this connection, never inside [open], [send] or [close]; the queue has the bounds of a
 * socket's. A null [port] is an address that is no longer the listener's: it only reports closed.
 */
internal class OwnConnection(
    private val port: RelayPort?,
    private val listener: SignalingListener,
) : SignalingTransport, RelayPeer {
    private val events = LinkedBlockingQueue<Event>()
    private val queuedFrames = AtomicInteger()
    private val queuedBytes = AtomicInteger()
    private val started = AtomicBoolean()
    private val ended = AtomicBoolean()
    private val id = port?.newId() ?: 0L
    @Volatile private var closedByUs = false

    override fun open() {
        if (closedByUs || !started.compareAndSet(false, true)) return
        Thread(::dispatch, "lan-own").apply { isDaemon = true }.start()
        if (port == null) return drop()
        events.add(Event.Opened)
        if (!port.connect(id, this)) drop()
    }

    override fun send(frame: SignalingFrame): Boolean {
        if (!started.get() || ended.get()) return false
        port?.frame(id, frame.text)
        return true
    }

    override fun close() {
        closedByUs = true
        end()
    }

    override fun deliver(text: String) {
        if (ended.get()) return
        val bytes = text.toByteArray().size
        val frames = queuedFrames.incrementAndGet()
        if (frames > MAX_QUEUED_FRAMES || queuedBytes.addAndGet(bytes) > MAX_QUEUED_BYTES) {
            // What is queued stays: clearing could take away a Closed another thread just added.
            drop()
        } else {
            events.add(Event.Message(text, bytes))
        }
    }

    override fun ping() {
        port?.pong(id)
    }

    override fun closeWith(code: Int, reason: String) = drop()

    override fun drop() = end()

    private fun end() {
        if (!ended.compareAndSet(false, true)) return
        events.add(Event.Closed)
        port?.disconnect(id)
    }

    private fun dispatch() {
        while (true) {
            val event = events.take()
            if (event is Event.Message) {
                queuedFrames.decrementAndGet()
                queuedBytes.addAndGet(-event.bytes)
            }
            if (!closedByUs) report(event)
            if (event == Event.Closed) return
        }
    }

    private fun report(event: Event) {
        // A failing listener must not leave the thread and its queue behind.
        runCatching {
            when (event) {
                Event.Opened -> listener.onOpened()
                is Event.Message -> listener.onMessage(SignalingFrame(event.text))
                Event.Closed -> listener.onClosed()
            }
        }
    }

    private sealed interface Event {
        data object Opened : Event

        class Message(val text: String, val bytes: Int) : Event

        data object Closed : Event
    }
}
