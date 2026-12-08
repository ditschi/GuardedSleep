package org.guardedsleep.app.link

import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.platform.BuildConfig

/**
 * Gate evidence at the parent (debug builds only): `rtp_first_in` when inbound audio packets start
 * to arrive after a pause, `playback_start` when the decoded audio first has a level after a pause.
 * The 5 s stats poll is too coarse for the gate's latency check (quiet-link-no-rtp AC-3b), so the
 * packet counter is read on the 100 ms audio tick. Counts and times only; it decides nothing.
 */
internal class ParentAudioProbe(private val emit: (String) -> Unit = { PocLog.event(it) }) {
    private val playback = OnsetProbe(GAP_MS)
    private val inbound = OnsetProbe(GAP_MS)
    private var lastPackets = -1L
    private var polling = false

    /** One audio tick: the decoded level (if any) and the inbound packet counter of [port]. */
    fun tick(rms: Double?, port: AttemptPort?, now: ElapsedMs, post: (() -> Unit) -> Unit) {
        // The one debug check: release builds read and emit nothing.
        if (!BuildConfig.DEBUG) return
        rms?.let { onLevel(it, now.value) }
        poll(port, now.value, post)
    }

    /** The decoded audio's level of this tick; [nowMs] is the runner clock. */
    private fun onLevel(rms: Double, nowMs: Long) {
        if (playback.onSample(rms > LEVEL, nowMs)) emit("playback_start")
    }

    /** Reads the inbound packet counter of [port] once per call unless a read is still running. */
    private fun poll(port: AttemptPort?, nowMs: Long, post: (() -> Unit) -> Unit) {
        if (polling || port == null) return
        polling = true
        port.inboundPackets { n -> post { onPackets(n, nowMs) } }
    }

    internal fun onPackets(n: Long?, nowMs: Long) {
        polling = false
        if (n == null) return
        val grew = lastPackets >= 0 && n > lastPackets
        lastPackets = n
        if (inbound.onSample(grew, nowMs)) emit("rtp_first_in")
    }

    private companion object {
        /** A pause that counts as "after a quiet phase". */
        const val GAP_MS = 1_500L

        /** Above digital silence and the noise of an idle decoder. */
        const val LEVEL = 0.002
    }
}
