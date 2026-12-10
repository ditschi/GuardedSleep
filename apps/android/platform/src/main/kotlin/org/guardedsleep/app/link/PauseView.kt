package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.PauseUi

/**
 * The pause and the gentle-alert window as the parent shows them. The core decides both; this only
 * holds what it said and what survived a restart, and tells the effects what to store.
 */
internal class PauseView(private val clock: Clock, private val effects: ParentEffects) {
    var pause: PauseUi? = null
        private set

    /** The wall-clock end of the open gentle-alert window. */
    var softUntilWall: Long? = null

    /** A pause that survived a restart, until the core confirms it; an expired one is dropped. */
    fun showStored(untilWallMs: Long?, noiseSeen: Boolean) {
        pause =
            untilWallMs
                ?.takeIf { it > clock.wallMs() }
                ?.let { PauseUi(untilWallMs = it, noiseSeen = noiseSeen) }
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

    fun started(untilWall: Long, undoUntilWall: Long?) {
        pause =
            PauseUi(
                untilWallMs = untilWall,
                undoUntilWallMs = undoUntilWall,
                noiseSeen = pause?.noiseSeen == true,
            )
        effects.pauseChanged(untilWall, pause?.noiseSeen == true)
    }

    fun changed(untilWall: Long) {
        pause = pause?.copy(untilWallMs = untilWall) ?: PauseUi(untilWallMs = untilWall)
        effects.pauseChanged(untilWall, pause?.noiseSeen == true)
    }

    /** Loud noise during the pause is stored with it, so a restart shows it again. */
    fun markNoiseSeen() {
        val p = pause?.takeIf { !it.noiseSeen } ?: return
        pause = p.copy(noiseSeen = true)
        effects.pauseChanged(p.untilWallMs, true)
    }

    fun ended() {
        pause = null
        effects.pauseChanged(null)
    }
}
