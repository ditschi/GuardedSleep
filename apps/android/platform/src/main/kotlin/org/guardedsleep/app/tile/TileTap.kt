package org.guardedsleep.app.tile

import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.pausedAt

/** What a tap on the tile did: asked for a pause (possibly after unlock) or opened the app. */
enum class TileTapResult {
    PAUSE_REQUESTED,
    OPEN_APP,
}

/**
 * A tap on the tile (`parent-alerts` "Pause from the Quick Settings tile"). [unlockAndRun] is
 * Android's `unlockAndRun`: it runs its block at once on an unlocked device and after the unlock on
 * a locked one.
 */
fun tapTile(
    controller: AppController,
    wallNowMs: Long,
    screenReader: Boolean,
    unlockAndRun: (Runnable) -> Unit,
): TileTapResult {
    val active = tileModel(controller.app.value, controller.parent.value, wallNowMs).state
    // The app opens on its own screen: the monitor with the pause banner while a parent session
    // monitors, Home without one; the tile needs no destination extra.
    if (active != TileState.ACTIVE || controller.parent.value.pausedAt(wallNowMs)) {
        return TileTapResult.OPEN_APP
    }
    unlockAndRun { controller.startPause(PAUSE_MINUTES, screenReader) }
    return TileTapResult.PAUSE_REQUESTED
}

/** The same 10 minutes as Pause on the monitor and in the notification. */
const val PAUSE_MINUTES = 10
