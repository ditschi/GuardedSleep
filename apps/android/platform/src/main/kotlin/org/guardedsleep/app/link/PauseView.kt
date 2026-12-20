package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.PauseUi

/**
 * Quiet and the gentle start as the parent shows them. The core decides both; this only
 * holds what it said and what survived a restart, and tells the effects what to store.
 */
internal class PauseView(private val clock: Clock, private val effects: ParentEffects) {
    var pause: PauseUi? = null
        private set

    /** The wall-clock end of the open gentle-alert window. */
    var softUntilWall: Long? = null

    /** A pause that survived a restart, until the core confirms it; an expired one is dropped. */
    fun showStored(untilWallMs: Long?) {
        pause =
            untilWallMs
                ?.takeIf { it > clock.wallMs() }
                ?.let { PauseUi(untilWallMs = it) }
    }

    /** The core opened the window until [untilWall]; the effects store it for a restart. */
    fun softOpened(untilWall: Long) {
        softUntilWall = untilWall
        effects.softWindowOpened(untilWall)
    }

    /** The core closed the window for a pause: nothing to show, nothing to restore. */
    fun softClosed() {
        softUntilWall = null
        effects.softWindowClosed()
    }

    fun showStoredSoft(untilWallMs: Long?) {
        softUntilWall = untilWallMs?.takeIf { it > clock.wallMs() }
    }

    /** The pairing or the role is gone: no pause and no gentle-alert window to show. */
    fun clear() {
        pause = null
        softUntilWall = null
    }

    fun started(untilWall: Long) {
        pause = PauseUi(untilWallMs = untilWall)
        effects.pauseChanged(untilWall)
    }

    fun changed(untilWall: Long) = started(untilWall)

    fun ended() {
        pause = null
        effects.pauseChanged(null)
    }
}
