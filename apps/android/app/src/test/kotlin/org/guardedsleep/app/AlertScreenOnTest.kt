package org.guardedsleep.app

import android.content.Intent
import android.os.Looper
import android.view.WindowManager
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.ui.FakeAppController
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The alert activity keeps the screen on (`FLAG_KEEP_SCREEN_ON`, next to show-when-locked and
 * turn-screen-on) for the whole alert and clears it when the alert ends or the parent pauses
 * (`parent-alerts` "Alert sequence").
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AlertScreenOnTest {
    private val controller = FakeAppController(parent = ParentMonitorState(noiseAlertActive = true))

    @After
    fun restore() {
        AlertActivity.controllerProvider = { it.graph().controller }
    }

    private fun start(kind: String): AlertActivity {
        AlertActivity.controllerProvider = { controller }
        val intent =
            Intent(
                androidx.test.core.app.ApplicationProvider.getApplicationContext(),
                AlertActivity::class.java,
            )
        intent.putExtra(AlertIntents.EXTRA_KIND, kind)
        return Robolectric.buildActivity(AlertActivity::class.java, intent).setup().get()
    }

    private fun AlertActivity.screenOn() =
        window.attributes.flags and WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON != 0

    private fun idle(ms: Long = 0) =
        shadowOf(Looper.getMainLooper()).idleFor(ms, TimeUnit.MILLISECONDS)

    @Test
    fun theScreenStaysOnForTheWholeAlert() {
        // spec: parent-alerts/screen-stays-on-for-the-whole-alert
        val activity = start(AlertIntents.KIND_NOISE)
        assertTrue("on at the alert start", activity.screenOn())
        for (minute in 1..5) {
            idle(60_000)
            assertTrue("still on after $minute min", activity.screenOn())
        }
    }

    @Test
    fun theScreenFlagIsClearedWhenTheAlertEnds() {
        // spec: parent-alerts/wake-lock-released-at-the-alert-end
        val activity = start(AlertIntents.KIND_NOISE)
        assertTrue(activity.screenOn())
        controller.parentFlow.value = controller.parentFlow.value.copy(noiseAlertActive = false)
        idle()
        assertFalse("cleared at the alert end", activity.screenOn())
    }

    @Test
    fun theScreenFlagIsClearedWhenTheParentPauses() {
        // spec: parent-alerts/wake-lock-released-at-the-alert-end
        val activity = start(AlertIntents.KIND_NOISE)
        assertTrue(activity.screenOn())
        controller.parentFlow.value =
            controller.parentFlow.value.copy(pause = PauseUi(untilWallMs = 1_000_000L))
        idle()
        assertFalse("cleared on pause", activity.screenOn())
        assertTrue("the alert screen gives way to the monitor", activity.isFinishing)
    }
}
