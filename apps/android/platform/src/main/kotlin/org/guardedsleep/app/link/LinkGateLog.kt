package org.guardedsleep.app.link

import org.guardedsleep.app.config.TalkPolicy
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.TalkReceiverStats
import org.guardedsleep.app.media.TalkSendStats
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus

/**
 * The state evidence lines the emulator gate reads from a link, once per change. Nothing here
 * decides anything.
 */
internal class LinkGateLog {
    private var lastState: LinkState? = null
    private var lastShape: Triple<LinkState, UByte, String?>? = null

    fun status(s: LinkStatus) {
        val shape = Triple(s.state, s.level, s.cause)
        if (shape == lastShape) return
        PocLog.event(
            "state",
            "state" to s.state.name.lowercase(),
            "level" to s.level,
            "cause" to s.cause,
        )
        if (s.state == LinkState.CONNECTED && lastState != LinkState.CONNECTED) {
            PocLog.event("pairing_verified")
        }
        if (s.state == LinkState.FAILED_NEEDS_USER && lastState != s.state) {
            PocLog.event("failed", "reason" to (s.key ?: "failed_needs_user"))
        }
        lastShape = shape
        lastState = s.state
    }

    private var lastTalkRtpAt = ElapsedMs.ZERO
    private var lastTalkOutAt = ElapsedMs.ZERO

    /** The baby: the talk receiver's packet counter, about once a second. */
    fun talkRtp(now: ElapsedMs, s: TalkReceiverStats, leased: Boolean) {
        if (now - lastTalkRtpAt < TalkPolicy.OUTSIDE_POLL_MS - 100) return
        lastTalkRtpAt = now
        PocLog.event("talk_rtp", "packets" to s.packetsReceived, "leased" to leased)
        if (leased) {
            PocLog.event(
                "talk_rx",
                "samples" to s.totalSamplesReceived,
                "concealed" to s.concealedSamples,
                "level" to "%.4f".format(s.audioLevel),
            )
        }
    }

    /** The parent's outbound talk audio is logged about once a second; true when one is due. */
    fun talkOutDue(now: ElapsedMs): Boolean {
        if (now - lastTalkOutAt < TalkPolicy.OUTSIDE_POLL_MS - 100) return false
        lastTalkOutAt = now
        return true
    }

    /** Packets sent and the source level of the parent's talk audio. */
    fun talkOut(s: TalkSendStats?) {
        if (s == null) return
        PocLog.event(
            "talk_out_level",
            "packets" to s.packetsSent,
            "level" to s.audioLevel?.let { "%.4f".format(it) },
        )
    }
}
