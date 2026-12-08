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
    private var sent = 0L
    private var received = 0L

    fun sample(counters: IceCounters?, attempt: UInt): IceStats? {
        if (this.attempt != attempt) {
            this.attempt = attempt
            sent = 0
            received = 0
        }
        counters ?: return null
        val dSent = (counters.requestsSent - sent).coerceAtLeast(0)
        val dReceived = (counters.responsesReceived - received).coerceAtLeast(0)
        sent = counters.requestsSent
        received = counters.responsesReceived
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
    private var received = 0L
    private var lost = 0L

    fun sample(received: Long, lost: Long): Double? {
        val dReceived = (received - this.received).coerceAtLeast(0)
        val dLost = (lost - this.lost).coerceAtLeast(0)
        this.received = received
        this.lost = lost
        val total = dReceived + dLost
        return if (total < MIN_PACKETS) null else dLost.toDouble() / total
    }

    private companion object {
        const val MIN_PACKETS = 20
    }
}
