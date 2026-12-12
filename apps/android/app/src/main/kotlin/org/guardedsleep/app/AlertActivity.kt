package org.guardedsleep.app

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch
import org.guardedsleep.app.ui.LinkAlarmScreen
import org.guardedsleep.app.ui.NoiseAlertScreen
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.ScreenFlashOverlay
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.wiring.AlertIntents

/** Full-screen alert over the lock screen, launched by the alarm notifications. */
@OptIn(ExperimentalComposeUiApi::class)
class AlertActivity : ComponentActivity() {
    private val overKeyguard = OverKeyguardRefresh()
    private var kind by mutableStateOf(AlertIntents.KIND_LINK)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(
                WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or
                    WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON
            )
        }
        kind = intent.getStringExtra(AlertIntents.EXTRA_KIND) ?: AlertIntents.KIND_LINK
        val controller = controllerProvider(this)
        // The screen stays on for the whole alert and no longer: the flag follows the alert, so a
        // pause or the end clears it even when the activity stays open a moment.
        lifecycleScope.launch {
            controller.parent.collect {
                setKeepScreenOn(kind != AlertIntents.KIND_NOISE || it.alertRunning())
                // A pause from the notification gives the alert screen way to the monitor
                // (`parent-alerts` "Pause", "Pause from the alert screen").
                if (kind == AlertIntents.KIND_NOISE && it.pause != null) finish()
            }
        }
        overKeyguard.register(this)
        setContent {
            CompositionLocalProvider(LocalOverKeyguard provides overKeyguard.value) {
                Box(Modifier.fillMaxSize().semantics { testTagsAsResourceId = true }) {
                    if (kind == AlertIntents.KIND_NOISE)
                        NoiseAlertScreen(controller, onClose = ::finish)
                    else LinkAlarmScreen(controller, onClose = ::finish)
                    ScreenFlashOverlay(controller)
                }
            }
        }
    }

    private fun setKeepScreenOn(on: Boolean) {
        if (on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    private fun ParentMonitorState.alertRunning() = noiseAlertActive && pause == null

    override fun onStart() {
        super.onStart()
        overKeyguard.refreshFrom(this)
    }

    override fun onResume() {
        super.onResume()
        overKeyguard.refreshFrom(this)
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) overKeyguard.refreshFrom(this)
    }

    override fun onDestroy() {
        overKeyguard.unregister(this)
        super.onDestroy()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        kind = intent.getStringExtra(AlertIntents.EXTRA_KIND) ?: AlertIntents.KIND_LINK
    }

    companion object {
        /** The controller the alert shows; replaced by tests that need no real app graph. */
        internal var controllerProvider: (AlertActivity) -> AppController = {
            it.graph().controller
        }
    }
}
