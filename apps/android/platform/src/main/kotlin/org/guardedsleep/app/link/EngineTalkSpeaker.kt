package org.guardedsleep.app.link

import org.guardedsleep.app.media.AttemptId
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.TalkSpeaker

/**
 * The baby's talk speaker on one engine and the link's attempts. Remembers which attempt holds the
 * lease, so the runner can end the playout when that attempt closes.
 */
internal class EngineTalkSpeaker(
    private val engine: MediaEngine,
    private val attempts: Map<AttemptId, AttemptPort>,
) : TalkSpeaker {
    /** The attempt whose receiver is enabled; null outside a lease. */
    var leased: AttemptId? = null
        private set

    override fun setReceiverEnabled(attempt: AttemptId, enabled: Boolean) {
        // Exactly one attempt's receiver is ever enabled; all others stay disabled.
        for ((h, p) in attempts) p.setTalkReceiverEnabled(enabled && h == attempt)
        leased = if (enabled) attempt else null
    }

    override fun setReceiverGain(attempt: AttemptId, gain: Double) {
        attempts[attempt]?.setTalkReceiverGain(gain)
    }

    override fun setSpeakerMuted(muted: Boolean) = engine.setTalkSpeakerMuted(muted)

    override fun playChime(gain: Double, onDone: () -> Unit) = engine.playTalkChime(gain, onDone)

    override fun stopChime() = engine.stopTalkChime()

    override fun logRoute() = engine.logTalkRoute()
}
