package org.guardedsleep.app.tile

import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.pausedAt

/** Whether the Quick Settings tile can be used: active while a parent session monitors. */
enum class TileState {
    ACTIVE,
    UNAVAILABLE,
}

/** What the tile's subtitle says, as a catalogue key plus its one parameter (`parent-alerts`). */
sealed interface TileSubtitle {
    data object Connected : TileSubtitle

    data object Connecting : TileSubtitle

    data object NoConnection : TileSubtitle

    /** A pause of noise alerts runs until [wallMs] (wall clock); shown in the device's format. */
    data class PausedUntil(val wallMs: Long) : TileSubtitle

    data object NotMonitoring : TileSubtitle
}

/** The tile as a pure function of the contract models. */
data class TileModel(val state: TileState, val subtitle: TileSubtitle)

/**
 * Maps the contract models to the tile; the tile decides nothing the core did not decide. A running
 * pause names its end; otherwise the link phase and level give the plain status words.
 */
fun tileModel(app: AppState, parent: ParentMonitorState, wallNowMs: Long): TileModel {
    if (app.role != Role.PARENT || !app.monitoring) {
        return TileModel(TileState.UNAVAILABLE, TileSubtitle.NotMonitoring)
    }
    val subtitle =
        when {
            parent.pausedAt(wallNowMs) -> TileSubtitle.PausedUntil(parent.pause?.untilWallMs ?: 0L)
            parent.link.phase == LinkPhase.CONNECTED -> TileSubtitle.Connected
            parent.link.level >= 2 -> TileSubtitle.NoConnection
            else -> TileSubtitle.Connecting
        }
    return TileModel(TileState.ACTIVE, subtitle)
}
