package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.TalkDeny
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.model.TalkVolumeSteps
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.TalkDenyReason
import uniffi.guardedsleep_core.TalkEndReason
import uniffi.guardedsleep_core.TalkLevel
import uniffi.guardedsleep_core.TalkStatus
import uniffi.guardedsleep_core.Talker

/** Core talk-back vocabulary onto the UI contract (and back for the volume). */
internal object TalkMapping {
    fun end(r: TalkEndReason): TalkEnd =
        when (r) {
            TalkEndReason.RELEASED -> TalkEnd.RELEASED
            TalkEndReason.LIMIT -> TalkEnd.LIMIT
            TalkEndReason.NO_ANSWER -> TalkEnd.NO_ANSWER
            TalkEndReason.LINK_LOST -> TalkEnd.LINK_LOST
            TalkEndReason.MIC_FAILED -> TalkEnd.MIC_FAILED
            TalkEndReason.ALERT -> TalkEnd.ALERT
            TalkEndReason.SWITCHED_OFF -> TalkEnd.SWITCHED_OFF
            TalkEndReason.STOPPED -> TalkEnd.STOPPED
        }

    /** The reason and the retry delay in ms for budget and an old baby's cooldown. */
    fun deny(r: TalkDenyReason?): Pair<TalkDeny, Long?> =
        when (r) {
            null -> TalkDeny.UNKNOWN to null
            TalkDenyReason.Off -> TalkDeny.OFF to null
            TalkDenyReason.Unsupported -> TalkDeny.UNSUPPORTED to null
            TalkDenyReason.Muted -> TalkDeny.MUTED to null
            TalkDenyReason.Busy -> TalkDeny.BUSY to null
            TalkDenyReason.Rate -> TalkDeny.RATE to null
            // An old baby's cooldown is shown like a budget wait (`talk-then-listen` D1).
            is TalkDenyReason.Cooldown -> TalkDeny.BUDGET to r.retryInMs.toLong()
            is TalkDenyReason.Budget -> TalkDeny.BUDGET to r.retryInMs.toLong()
        }

    /** The core's percent step for a stored volume (the core snaps to its grid again). */
    fun level(pct: Int): TalkLevel = TalkLevel(TalkVolumeSteps.snap(pct).toUByte())

    /** What the baby device's status says about talking, while no talk runs. */
    fun availability(
        connected: Boolean,
        peer: DeviceStatus?,
        peerAt: ElapsedMs,
        now: ElapsedMs,
    ): TalkUi {
        if (!connected) return TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED)
        val s = peer ?: return TalkUi.Idle
        val retry = s.talkRetryInMs?.toLong()?.takeIf { it > 0 }?.let { peerAt + it }
        return when {
            s.talk == TalkStatus.OFF -> TalkUi.Unavailable(TalkUnavailable.OFF)
            s.talk == TalkStatus.UNSUPPORTED -> TalkUi.Unavailable(TalkUnavailable.UNSUPPORTED)
            s.talk == TalkStatus.MUTED -> TalkUi.Unavailable(TalkUnavailable.MUTED)
            s.talker == Talker.OTHER -> TalkUi.Unavailable(TalkUnavailable.OTHER_TALKING)
            retry != null && now < retry ->
                TalkUi.Unavailable(TalkUnavailable.COOLDOWN, retry.value)
            else -> TalkUi.Idle
        }
    }

    fun noisePause(noisePaused: Boolean, talking: Boolean, talker: Talker?): NoisePause? {
        if (!noisePaused) return null
        return if (talking || talker == Talker.YOU) NoisePause.YOU else NoisePause.OTHER
    }
}
