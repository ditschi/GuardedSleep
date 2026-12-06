package org.guardedsleep.app

import org.guardedsleep.app.tile.TileModel
import org.guardedsleep.app.tile.TileState
import org.guardedsleep.app.tile.TileSubtitle
import org.guardedsleep.app.tile.tileModel
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Test

/** The Quick Settings tile's state and subtitle from the contract models (`parent-alerts`). */
class QuickTileModelTest {
    private val monitoring = AppState(role = Role.PARENT, monitoring = true)

    private fun parent(phase: LinkPhase, level: Int = 0, pause: PauseUi? = null) =
        ParentMonitorState(link = LinkUi(phase = phase, level = level), pause = pause)

    private fun tile(parent: ParentMonitorState, app: AppState = monitoring, now: Long = NOW) =
        tileModel(app, parent, now)

    // spec: parent-alerts/tile-while-connected
    @Test
    fun theTileIsActiveAndConnectedWhileTheLinkIsUp() {
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.Connected),
            tile(parent(LinkPhase.CONNECTED)),
        )
    }

    // spec: parent-alerts/tile-during-an-outage
    @Test
    fun theSubtitleIsConnectingAtLevelOneAndNoConnectionFromLevelTwo() {
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.Connecting),
            tile(parent(LinkPhase.RECONNECTING, level = 1)),
        )
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.NoConnection),
            tile(parent(LinkPhase.RECONNECTING, level = 2)),
        )
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.NoConnection),
            tile(parent(LinkPhase.RECONNECTING, level = 3)),
        )
    }

    // spec: parent-alerts/tile-during-a-pause
    @Test
    fun theSubtitleNamesTheEndOfARunningPause() {
        val until = NOW + 10 * 60_000L
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.PausedUntil(until)),
            tile(parent(LinkPhase.CONNECTED, pause = PauseUi(untilWallMs = until))),
        )
        // A pause whose end has passed is no pause.
        assertEquals(
            TileModel(TileState.ACTIVE, TileSubtitle.Connected),
            tile(parent(LinkPhase.CONNECTED, pause = PauseUi(untilWallMs = NOW))),
        )
    }

    // spec: parent-alerts/tile-without-a-parent-session
    @Test
    fun theTileIsUnavailableWithoutAParentSession() {
        val unavailable = TileModel(TileState.UNAVAILABLE, TileSubtitle.NotMonitoring)
        val baby = AppState(role = Role.BABY, monitoring = true)
        val idle = AppState(role = Role.PARENT, monitoring = false)
        assertEquals(unavailable, tile(parent(LinkPhase.CONNECTED), app = baby))
        assertEquals(unavailable, tile(parent(LinkPhase.IDLE), app = idle))
    }

    private companion object {
        const val NOW = 1_800_000_000_000L
    }
}
