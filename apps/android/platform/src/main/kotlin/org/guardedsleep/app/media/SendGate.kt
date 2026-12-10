package org.guardedsleep.app.media

import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

/** A send rate in kbit/s, kept apart from the other plain numbers of the leak report. */
@JvmInline value class Kbps(val value: Int)

/** Outbound audio counters of one sender. */
data class SendCounters(val packetsSent: Long, val bytesSent: Long) {
    /** At least one packet left since [before]. */
    fun advancedFrom(before: SendCounters): Boolean = packetsSent > before.packetsSent
}

/** The platform's sender: the one thing [SendGate] drives. */
interface SendPort {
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
    fun quietSendLeak(rate: Kbps)

    fun audioResumeFailed()
}

/**
 * Mutes and resumes the monitoring sender through one serial [executor], and checks the result: a
 * muted sender that still emits packets is a quiet-send leak, an unmuted one that emits none is a
 * failed resume. Capture keeps running either way (the noise gate needs it). Without a hub the gate
 * [ownsTrack] and also enables or disables it; under a hub the track is shared, so only the
 * sender's attachment changes.
 */
class SendGate(
    private val port: SendPort,
    private val executor: ScheduledExecutorService,
    private val report: SendReport,
    private val ownsTrack: Boolean = true,
) {
    private val generation = AtomicInteger()

    /** The last decision, kept for [senderNegotiated]; touched on the executor only. */
    private var muted = false

    /** One call of [setSending]: its continuations stop once a newer call replaced it. */
    private inner class Ticket(private val number: Int) {
        /** Reads the counters and continues on the executor while this ticket is current. */
        fun sample(then: (SendCounters?) -> Unit) = port.counters { c ->
            executor.execute { if (isCurrent()) then(c) }
        }

        fun later(delayMs: Long, block: () -> Unit) {
            executor.schedule({ if (isCurrent()) block() }, delayMs, TimeUnit.MILLISECONDS)
        }

        private fun isCurrent() = number == generation.get()
    }

    fun setSending(enabled: Boolean) {
        val ticket = Ticket(generation.incrementAndGet())
        executor.execute {
            muted = !enabled
            if (enabled) resume(ticket) else mute(ticket)
        }
    }

    /**
     * The sender gained its ssrc and encoding (local description set, or the transport came up).
     * Before that a detach can be lost (no encoding to deactivate), so a standing mute is applied
     * again; a standing resume needs nothing. No new checks: the ones of the mute still run.
     */
    fun senderNegotiated() {
        executor.execute {
            if (!muted) return@execute
            if (ownsTrack) port.setTrackEnabled(false)
            port.setTrack(false)
        }
    }

    private fun mute(ticket: Ticket) {
        if (ownsTrack) port.setTrackEnabled(false)
        port.setTrack(false)
        ticket.later(LEAK_BASELINE_MS) {
            ticket.sample { before ->
                ticket.later(LEAK_WINDOW_MS) {
                    ticket.sample { after -> checkLeak(before, after) }
                }
            }
        }
    }

    private fun resume(ticket: Ticket) {
        port.setTrack(true)
        if (ownsTrack) port.setTrackEnabled(true)
        ticket.sample { before ->
            ticket.later(RESUME_WINDOW_MS) {
                ticket.sample { after -> if (stalled(before, after)) report.audioResumeFailed() }
            }
        }
    }

    private fun checkLeak(before: SendCounters?, after: SendCounters?) {
        if (before == null || after == null) return
        if (!after.advancedFrom(before)) return
        val bits = (after.bytesSent - before.bytesSent) * 8
        report.quietSendLeak(Kbps((bits / LEAK_WINDOW_MS).toInt().coerceAtLeast(1)))
    }

    /** Both readings exist and no packet left between them. */
    private fun stalled(before: SendCounters?, after: SendCounters?): Boolean {
        if (before == null || after == null) return false
        return !after.advancedFrom(before)
    }

    companion object {
        /** Let the sender drain before the first reading. */
        const val LEAK_BASELINE_MS = 1_000L
        const val LEAK_WINDOW_MS = 10_000L
        const val RESUME_WINDOW_MS = 1_000L
    }
}
