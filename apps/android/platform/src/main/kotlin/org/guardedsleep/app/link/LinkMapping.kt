package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.SlowCause
import uniffi.guardedsleep_core.AlertMode
import uniffi.guardedsleep_core.LinkQuality as CoreQuality
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.OtherParent
import uniffi.guardedsleep_core.QualityCause

object LinkMapping {
    /** What a run reports when it ends on an unexpected exception: a failure without a copy key. */
    val RUN_FAILED =
        LinkStatus(
            LinkState.FAILED_NEEDS_USER,
            0u,
            null,
            null,
            null,
            null,
            null,
            null,
            AlertMode.TONE,
            // stub for the child state UI step
            false,
        )

    /** The line's value; null for a single pairing and for a baby that does not tell. */
    fun otherParent(state: OtherParent?): OtherParentUi? =
        when (state) {
            OtherParent.CONNECTED -> OtherParentUi.CONNECTED
            OtherParent.ABSENT -> OtherParentUi.ABSENT
            OtherParent.NONE,
            null -> null
        }

    fun phase(state: LinkState): LinkPhase =
        when (state) {
            LinkState.CONNECTING -> LinkPhase.CONNECTING
            LinkState.CONNECTED -> LinkPhase.CONNECTED
            LinkState.RECONNECTING -> LinkPhase.RECONNECTING
            LinkState.PEER_STOPPED -> LinkPhase.PEER_STOPPED
            LinkState.FAILED_NEEDS_USER -> LinkPhase.FAILED_NEEDS_USER
            LinkState.STOPPED -> LinkPhase.STOPPED
        }

    fun causeHint(key: String?): CauseHint? =
        when (key) {
            "server_unreachable" -> CauseHint.SERVER_UNREACHABLE
            "lan_unreachable" -> CauseHint.LAN_UNREACHABLE
            "peer_absent" -> CauseHint.PEER_ABSENT
            "media_blocked" -> CauseHint.MEDIA_BLOCKED
            "pair_again" -> CauseHint.PAIR_AGAIN
            "baby_unrecognised" -> CauseHint.BABY_UNRECOGNISED
            "baby_unreachable" -> CauseHint.BABY_UNREACHABLE
            else -> null
        }

    fun linkHint(key: String): LinkHint? =
        when (key) {
            "clock_skew" -> LinkHint.CLOCK_SKEW
            "recovery_path_unavailable" -> LinkHint.RECOVERY_PATH_UNAVAILABLE
            else -> null
        }

    fun linkUi(
        status: LinkStatus,
        quality: LinkQuality,
        hints: Set<LinkHint> = emptySet(),
    ): LinkUi {
        val phase = phase(status.state)
        val escalating = phase == LinkPhase.CONNECTING || phase == LinkPhase.RECONNECTING
        return LinkUi(
            phase = phase,
            level = if (escalating) status.level.toInt() else 0,
            lastAliveElapsedMs = status.lastAliveMs?.toLong(),
            downSinceElapsedMs = status.downSinceMs?.toLong(),
            nextLevelAtElapsedMs = status.nextLevelAtMs?.toLong(),
            acknowledgedUntilElapsedMs = status.acknowledgedUntil?.toLong(),
            causeHint = causeHint(status.cause),
            // update_required also arrives as a sticky cause while connected or reconnecting.
            failureKey =
                if (phase == LinkPhase.FAILED_NEEDS_USER) status.key
                else status.cause.takeIf { it == "update_required" },
            quality = if (phase == LinkPhase.CONNECTED) quality else LinkQuality.UNKNOWN,
            hints = hints,
            placesTaken = status.cause == "places_full",
        )
    }

    /** The core's rating; the platform keeps no thresholds of its own. */
    fun rating(quality: CoreQuality): LinkQuality =
        when (quality) {
            is CoreQuality.Good -> LinkQuality.GOOD
            is CoreQuality.Slow -> LinkQuality.SLOW
            is CoreQuality.Poor -> LinkQuality.POOR
        }

    fun slowCause(cause: QualityCause?): SlowCause? =
        when (cause) {
            QualityCause.MOBILE_DATA -> SlowCause.MOBILE_DATA
            QualityCause.RELAYED -> SlowCause.RELAYED
            null -> null
        }
}
