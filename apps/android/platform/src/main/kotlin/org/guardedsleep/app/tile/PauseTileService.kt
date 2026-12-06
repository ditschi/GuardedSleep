package org.guardedsleep.app.tile

import android.annotation.SuppressLint
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.launch
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.locale.localizedContext
import org.guardedsleep.app.platform.R as PlatformR
import org.guardedsleep.app.wiring.ScreenReader
import org.guardedsleep.app.wiring.platformServices

/**
 * The Quick Settings tile (`parent-alerts` "Quick Settings tile status"): it renders [tileModel]
 * while the shade is open and sends the same Pause as the monitor on a tap. All rules stay in the
 * core; the tile adds an entry point only.
 *
 * Doc: https://developer.android.com/develop/ui/views/quicksettings-tiles
 */
class PauseTileService : TileService() {
    private var scope: CoroutineScope? = null
    private var listening: Job? = null

    override fun onStartListening() {
        super.onStartListening()
        val controller = platformServices().controller
        val newScope = CoroutineScope(Dispatchers.Main.immediate)
        scope = newScope
        // Only while the shade is open (design D2): nothing runs while it is closed.
        listening = newScope.launch {
            combine(controller.app, controller.parent) { app, parent -> app to parent }
                .collect { (app, parent) -> render(tileModel(app, parent, wallNow())) }
        }
    }

    override fun onStopListening() {
        listening?.cancel()
        scope = null
        super.onStopListening()
    }

    override fun onClick() {
        val controller = platformServices().controller
        val result =
            tapTile(controller, wallNow(), ScreenReader.active(this)) { block ->
                // Android asks to unlock first and runs the block after (owner, 2026-12-05).
                unlockAndRun(block)
            }
        if (result == TileTapResult.OPEN_APP) openApp()
    }

    private fun wallNow() = System.currentTimeMillis()

    private fun render(model: TileModel) {
        val tile = qsTile ?: return
        val text = localizedContext(this, platformServices().settings.current.settings.language)
        tile.label = text.getString(R.string.native_notif_app_title)
        tile.state =
            if (model.state == TileState.ACTIVE) Tile.STATE_ACTIVE else Tile.STATE_UNAVAILABLE
        tile.icon = Icon.createWithResource(this, PlatformR.drawable.ic_stat_parent)
        // Tile subtitles exist from Android 10; older shades show the label and the state only.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            tile.subtitle = subtitle(text, model.subtitle)
        }
        tile.updateTile()
    }

    private fun subtitle(text: Context, subtitle: TileSubtitle): String =
        when (subtitle) {
            TileSubtitle.Connected -> text.getString(R.string.native_notif_tile_connected)
            TileSubtitle.Connecting -> text.getString(R.string.native_notif_tile_connecting)
            TileSubtitle.NoConnection -> text.getString(R.string.native_notif_tile_no_connection)
            TileSubtitle.NotMonitoring -> text.getString(R.string.native_notif_tile_not_monitoring)
            is TileSubtitle.PausedUntil ->
                text.getString(
                    R.string.native_notif_tile_paused_until,
                    // The device's own time format, in the app language.
                    DateFormat.getTimeInstance(
                            DateFormat.SHORT,
                            text.resources.configuration.locales[0],
                        )
                        .format(Date(subtitle.wallMs)),
                )
        }

    private fun openApp() {
        val activity = platformServices().entryPoints.mainActivity
        val intent = Intent(this, activity).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startActivityAndCollapse(
                PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE)
            )
        } else {
            // Legacy branch only (API 26-33): the PendingIntent overload does not exist there. The
            // lint check targets Android 14+, which takes the branch above.
            @Suppress("DEPRECATION")
            @SuppressLint("StartActivityAndCollapseDeprecated")
            startActivityAndCollapse(intent)
        }
    }

    companion object {
        /** Stable id for tests that name the tile (a tile has no `testTag`). */
        const val TEST_ID = "qs_tile_pause"
    }
}
