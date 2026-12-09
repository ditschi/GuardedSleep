package org.guardedsleep.app.media.libwebrtc

import java.util.concurrent.atomic.AtomicInteger

/**
 * Gate evidence (debug builds): how long after the gate opened the sender's packet counter first
 * grows. The 5 s stats poll is far too coarse for that, so after each opening the counter is read
 * every [POLL_MS] for at most [WINDOW_MS]. A newer opening replaces a running probe. Logs only the
 * delay, never a packet or an address.
 */
internal class FirstPacketProbe(
    private val readPackets: ((Long) -> Unit) -> Unit,
    private val isClosed: () -> Boolean,
    private val schedule: (Long, () -> Unit) -> Unit,
    private val now: () -> Long,
    private val onFirst: (afterMs: Long) -> Unit,
) {
    private val generation = AtomicInteger()

    /** [gateAtMs] is the clock time of the gate change, the zero of the measured delay. */
    fun start(gateAtMs: Long) {
        poll(generation.incrementAndGet(), gateAtMs, null)
    }

    private fun poll(gen: Int, gateAtMs: Long, base: Long?) {
        if (isClosed() || now() - gateAtMs > WINDOW_MS) return
        if (gen != generation.get()) return
        readPackets { sent ->
            if (gen != generation.get()) return@readPackets
            if (base != null && sent > base) {
                onFirst(now() - gateAtMs)
            } else {
                schedule(POLL_MS) { poll(gen, gateAtMs, base ?: sent) }
            }
        }
    }

    companion object {
        const val POLL_MS = 30L
        const val WINDOW_MS = 2_000L
    }
}
