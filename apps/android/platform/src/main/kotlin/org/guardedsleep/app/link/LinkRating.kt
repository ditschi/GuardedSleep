package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.SlowCause
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkQuality as CoreQuality

/**
 * The core's rating of the live link and the diagnostics beside it, kept for the parent's [LinkUi]:
 * the rating, the expected alert delay and its cause while slow, and the ICE round-trip time.
 * Everything is cleared when the link leaves CONNECTED.
 */
internal class LinkRating {
    var quality = LinkQuality.UNKNOWN
        private set

    private var slowDelayS: Int? = null
    private var slowCause: SlowCause? = null
    private var rttMs: Long? = null

    fun onQuality(e: LinkEvent.QualityChanged) {
        quality = LinkMapping.rating(e.quality)
        val slow = e.quality as? CoreQuality.Slow
        slowDelayS = slow?.expectedDelayS?.toInt()
        slowCause = if (slow != null) LinkMapping.slowCause(e.cause) else null
    }

    fun onRtt(ms: Long?) {
        rttMs = ms
    }

    fun clear() {
        quality = LinkQuality.UNKNOWN
        slowDelayS = null
        slowCause = null
        rttMs = null
    }

    /** The slow chip and diagnostics only show while this parent's own link is connected. */
    fun applyTo(link: LinkUi, connected: Boolean): LinkUi =
        link.copy(
            slowDelaySeconds = slowDelayS.takeIf { connected },
            slowCause = slowCause.takeIf { connected },
            rttMs = rttMs.takeIf { connected },
        )
}
