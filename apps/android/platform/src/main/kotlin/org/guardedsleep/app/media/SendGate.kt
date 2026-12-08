package org.guardedsleep.app.media

import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

/** Outbound audio counters of one sender. */
data class SendCounters(val packetsSent: Long, val bytesSent: Long)

/** The platform's sender: the one thing [SendGate] drives. */
interface SendPort<T> {
    /** Puts the microphone track on the sender or takes it off; false when libwebrtc refused. */
    fun setTrack(attached: Boolean): Boolean

    fun setTrackEnabled(enabled: Boolean)

    /** Null when the sender is gone; the callback may run on any thread. */
    fun counters(callback: (SendCounters?) -> Unit)
}

/**
 * What the two self-checks found; the platform hands both to the core (`quiet-link-no-rtp` 2.2).
 */
interface SendReport {
    fun quietSendLeak(kbps: Int)

    fun audioResumeFailed()
}

/**
 * Mutes and resumes the monitoring sender through one serial [executor], and checks the result: a
 * muted sender that still emits packets is a quiet-send leak, an unmuted one that emits none is a
 * failed resume. Capture keeps running either way (the noise gate needs it). Without a hub the gate
 * [ownsTrack] and also enables or disables it; under a hub the track is shared, so only the
 * sender's attachment changes.
 */
class SendGate<T>(
    private val port: SendPort<T>,
    private val executor: ScheduledExecutorService,
    private val report: SendReport,
    private val ownsTrack: Boolean = true,
) {
    private val generation = AtomicInteger()

    fun setSending(enabled: Boolean) {
        val mine = generation.incrementAndGet()
        executor.execute {
            if (enabled) resume(mine) else mute(mine)
        }
    }

    private fun mute(mine: Int) {
        if (ownsTrack) port.setTrackEnabled(false)
        port.setTrack(false)
        later(mine, LEAK_BASELINE_MS) {
            sample(mine) { before ->
                later(mine, LEAK_WINDOW_MS) { sample(mine) { after -> checkLeak(before, after) } }
            }
        }
    }

    private fun resume(mine: Int) {
        port.setTrack(true)
        if (ownsTrack) port.setTrackEnabled(true)
        sample(mine) { before ->
            later(mine, RESUME_WINDOW_MS) {
                sample(mine) { after ->
                    if (before != null && after != null && after.packetsSent <= before.packetsSent)
                        report.audioResumeFailed()
                }
            }
        }
    }

    private fun checkLeak(before: SendCounters?, after: SendCounters?) {
        if (before == null || after == null || after.packetsSent <= before.packetsSent) return
        val bits = (after.bytesSent - before.bytesSent) * 8
        report.quietSendLeak((bits / LEAK_WINDOW_MS).toInt().coerceAtLeast(1))
    }

    /** Reads the counters and continues on the executor, unless a newer call replaced [mine]. */
    private fun sample(mine: Int, then: (SendCounters?) -> Unit) = port.counters { c ->
        executor.execute { if (mine == generation.get()) then(c) }
    }

    private fun later(mine: Int, delayMs: Long, block: () -> Unit) {
        executor.schedule(
            { if (mine == generation.get()) block() },
            delayMs,
            TimeUnit.MILLISECONDS,
        )
    }

    companion object {
        /** Let the sender drain before the first reading. */
        const val LEAK_BASELINE_MS = 1_000L
        const val LEAK_WINDOW_MS = 10_000L
        const val RESUME_WINDOW_MS = 1_000L
    }
}
