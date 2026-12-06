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

    @Test
    fun theBannerShowsThatNoiseWasHeardDuringThePause() {
        firstRunAndPair()
        phones.baby.updateSettings { it.copy(threshold = 0.2f, holdSeconds = 3) }

        parentPausesOnTheMonitor()
        assertShown(Device.PARENT, "pause_noise_indicator")
        phones.injectNoise()
        stepUntil("the banner notes the noise", timeoutMs = 30_000) {
            phones.parent.parent.value.pause?.noiseSeen == true
        }
        assertShown(Device.PARENT, "pause_noise_indicator")
    }

    // spec: parent-alerts/gentle-alerts-banner
    @Test
    fun theBannerSaysGentleAlertsAfterAPauseEndedInQuiet() {
        firstRunAndPair()
        phones.baby.updateSettings { it.copy(threshold = 0.2f, holdSeconds = 3) }

        parentPausesOnTheMonitor()
        phones.injectNoise()
        // The banner's noise hint comes from the audio level; the core's quiet rule counts the
        // baby's loud reports, which need the noise to last past the hold time.
        step(20_000)
        // The microphone keeps delivering quiet samples, so the baby keeps reporting a quiet room.
        phones.injectNoise(rms = QUIET_ROOM_RMS)
        stepUntil("the core opens the gentle-alert window", timeoutMs = 600_000) {
            phones.parent.parent.value.softWindowUntilWallMs != null
        }
        assertShown(Device.PARENT, "gentle_alerts_banner")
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

    private companion object {
        // Well under the lowest threshold the core accepts (0.0015), so the gate never fires.
        const val QUIET_ROOM_RMS = 0.0005
    }
}
