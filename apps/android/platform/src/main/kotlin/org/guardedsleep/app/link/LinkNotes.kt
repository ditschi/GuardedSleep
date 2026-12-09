package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.ConnectionPath
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus

/**
 * What a link model remembers beside the core's status for the diagnostics: that the core refused
 * to send an oversized message (`alpha-connection-model` 5.3, security review of 3.4, M7) and, on
 * the parent, how the selected candidate pair runs.
 */
class LinkNotes {
    private var oversized = false

    /** How the link runs; null while unknown. */
    var path: ConnectionPath? = null
        private set

    fun onEvent(event: LinkEvent) {
        if (event is LinkEvent.Failed && event.reason == SIGNAL_OVERSIZED) oversized = true
    }

    /** A stats poll without a path keeps the last one. */
    fun onPath(seen: ConnectionPath?) {
        if (seen != null) path = seen
    }

    fun clearPath() {
        path = null
    }

    fun reset() {
        oversized = false
        path = null
    }

    /**
     * The link for the screen: [LinkMapping.linkUi] of [status] (or an empty one before the first
     * status) with the oversized-message cause while not connected; a connected link needs none.
     */
    fun linkUi(
        status: LinkStatus?,
        quality: LinkQuality,
        hints: Set<LinkHint>,
        stalePairingHint: Boolean = false,
    ): LinkUi {
        val ui =
            if (status == null) LinkUi(hints = hints)
            else
                LinkMapping.linkUi(status, quality, hints).copy(stalePairingHint = stalePairingHint)
        return if (oversized && ui.phase != LinkPhase.CONNECTED) {
            ui.copy(causeHint = CauseHint.SIGNAL_TOO_LARGE)
        } else {
            ui
        }
    }

    private companion object {
        /** The core's reason for a message it refused to send. */
        const val SIGNAL_OVERSIZED = "signal_oversized"
    }
}
