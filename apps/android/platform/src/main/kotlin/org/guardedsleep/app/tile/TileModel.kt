package org.guardedsleep.app.tile

import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ParentMonitorState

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

/** Maps the contract models to the tile; the tile decides nothing the core did not decide. */
fun tileModel(app: AppState, parent: ParentMonitorState, wallNowMs: Long): TileModel =
    TileModel(TileState.UNAVAILABLE, TileSubtitle.NotMonitoring)
