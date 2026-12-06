package org.guardedsleep.app.tile

import org.guardedsleep.app.ui.model.AppController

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
): TileTapResult = TileTapResult.OPEN_APP
