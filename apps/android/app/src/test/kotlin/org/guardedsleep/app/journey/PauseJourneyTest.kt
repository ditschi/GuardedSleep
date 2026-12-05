package org.guardedsleep.app.journey

import android.view.accessibility.AccessibilityManager
import androidx.test.core.app.ApplicationProvider
import org.junit.Test
import org.robolectric.Shadows.shadowOf

/**
 * The pause of noise alerts on a real parent phone (`rework-noise-alerting` 5.1, `parent-alerts`
 * "Pause from a running alert"): real UI over real controllers and cores ([TestPhones]); nodes are
 * selected by test id. The platform only renders the core's pause events.
 */
class PauseJourneyTest : JourneyHost() {
    // spec: parent-alerts/undo-stays-longer-with-a-screen-reader
    @Test
    fun undoStaysLongerWhileAScreenReaderIsActive() {
        firstRunAndPair()
        screenReaderIsActive()

        parentPausesOnTheMonitor()
        step(29_000)

        // 29 s after the start the Undo is still offered (8 s without a screen reader).
        assertShown(Device.PARENT, "pause_undo_button")
    }

    private fun screenReaderIsActive() {
        val manager =
            ApplicationProvider.getApplicationContext<android.app.Application>()
                .getSystemService(AccessibilityManager::class.java)
        shadowOf(manager).setTouchExplorationEnabled(true)
    }

    /** The one Pause control of the monitor: one tap pauses for 10 minutes. */
    private fun parentPausesOnTheMonitor() {
        assertShown(Device.PARENT, "alert_pause_button")
        tap(Device.PARENT, "alert_pause_button")
    }
}
