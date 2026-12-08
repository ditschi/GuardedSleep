package org.guardedsleep.app.link

import org.guardedsleep.app.media.IceCounters
import uniffi.guardedsleep_core.IceStats
import uniffi.guardedsleep_core.NetworkType

/**
 * Turns the cumulative ICE counters of one attempt into the per-interval figures the core rates
 * (`LinkInput.IceStats`). A new [attempt] starts from zero.
 */
class IceStatsSampler(private val network: () -> NetworkType?) {
    private var attempt: UInt? = null
    private val sent = Delta()
    private val received = Delta()

    fun sample(counters: IceCounters?, attempt: UInt): IceStats? {
        if (this.attempt != attempt) {
            this.attempt = attempt
            sent.reset()
            received.reset()
        }
        counters ?: return null
        val dSent = sent.of(counters.requestsSent)
        val dReceived = received.of(counters.responsesReceived)
        return IceStats(
            rttMs = counters.rttMs?.coerceAtLeast(0)?.toULong(),
            consentSent = dSent.toUInt(),
            consentReceived = dReceived.toUInt(),
            localCandidateType = counters.localCandidate,
            network = network(),
        )
    }
}

/**
 * Share of RTP packets lost in one interval; null below [MIN_PACKETS] (too few to say). Twin of
 * `rtpLossFraction` in `apps/web/src/lib/platform/ice-stats.ts`: keep the two in step.
 */
class RtpLossSampler {
    private val received = Delta()
    private val lost = Delta()

    fun sample(received: Long, lost: Long): Double? {
        val dReceived = this.received.of(received)
        val dLost = this.lost.of(lost)
        val total = dReceived + dLost
        return if (total < MIN_PACKETS) null else dLost.toDouble() / total
    }

    private companion object {
        const val MIN_PACKETS = 20
    }
}

/** Per-interval difference of one cumulative counter; a counter that went backwards counts as 0. */
private class Delta {
    private var last = 0L

    fun of(total: Long): Long {
        val delta = (total - last).coerceAtLeast(0)
        last = total
        return delta
    }

    fun reset() {
        last = 0
    }
}
