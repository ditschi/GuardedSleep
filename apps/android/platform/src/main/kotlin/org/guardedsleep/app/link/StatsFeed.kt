package org.guardedsleep.app.link

import org.guardedsleep.app.media.AttemptId
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceCounters
import org.guardedsleep.app.media.InboundAudioStats
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.NetworkType
import uniffi.guardedsleep_core.Role

/** What the [StatsFeed] needs from its runner: its thread, its core and its live attempt. */
internal interface StatsSink {
    fun post(task: () -> Unit)

    fun dispatch(input: LinkInput)

    /** The live attempt of a run that is still up, with its port; null while there is none. */
    fun live(): Pair<AttemptId, AttemptPort>?

    /** True while [id] is that live attempt. */
    fun isLive(id: AttemptId): Boolean
}

/**
 * Both roles hand the core the ICE statistics every few seconds; the parent adds the inbound RTP
 * loss (`quiet-link-no-rtp` 2.4). The samplers are fresh per attempt, so deltas never span two
 * connections.
 */
internal class StatsFeed(
    private val network: () -> NetworkType?,
    private val role: Role,
    private val listener: LinkListener,
    private val clock: Clock,
    private val sink: StatsSink,
) {
    private var iceSampler = IceStatsSampler(network)
    private var lossSampler = RtpLossSampler()

    /** A new attempt went live. */
    fun reset() {
        iceSampler = IceStatsSampler(network)
        lossSampler = RtpLossSampler()
    }

    fun poll() {
        val (id, attempt) = sink.live() ?: return
        attempt.iceStats { counters ->
            if (counters != null) sink.post { onIceCounters(id, counters) }
        }
        if (role == Role.BABY) return
        attempt.inboundAudioStats { stats ->
            if (stats != null) sink.post { onInbound(id, stats) }
        }
    }

    private fun onIceCounters(id: AttemptId, counters: IceCounters) {
        if (!sink.isLive(id)) return
        listener.onRtt(counters.rttMs)
        iceSampler.sample(counters, id.raw)?.let { sink.dispatch(LinkInput.IceStats(id.raw, it)) }
    }

    private fun onInbound(id: AttemptId, stats: InboundAudioStats) {
        if (!sink.isLive(id)) return
        listener.onInboundStats(stats, ElapsedMs(clock.elapsedMs()))
        lossSampler.sample(stats.packetsReceived, stats.packetsLost)?.let {
            sink.dispatch(LinkInput.RtpLoss(it))
        }
    }
}
