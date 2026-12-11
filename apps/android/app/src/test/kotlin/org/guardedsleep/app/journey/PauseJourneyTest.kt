package org.guardedsleep.app.journey

import android.content.Intent
import android.view.accessibility.AccessibilityManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.AlertActionReceiver
import org.guardedsleep.app.graph
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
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

    @After
    fun restoreTheReceiver() {
        AlertActionReceiver.controllerProvider = { it.graph().controller }
    }

    // spec: parent-alerts/one-tap-pauses-for-10-minutes
    @Test
    fun theNotificationPauseButtonPausesForTenMinutesAndStopsTheAlert() {
        firstRunAndPair()
        raiseNoiseAlert()

        // The Pause button of the notification: the real receiver, no unlock.
        AlertActionReceiver.controllerProvider = { phones.parent }
        val context = ApplicationProvider.getApplicationContext<android.app.Application>()
        AlertActionReceiver().onReceive(context, Intent(AlertIntents.ACTION_PAUSE))
        step(0)

        val pause = phones.parent.parent.value.pause
        assertNotNull("the core runs a pause", pause)
        val remaining = pause!!.untilWallMs - phones.wallMs()
        assertEquals("10 minutes", 10 * 60_000L, remaining)
        // The alert screen runs while an event is active and no pause runs (AlertActivity); the
        // model keeps the event flag until the core ends the event, so a pause is what stops it.
        val state = phones.parent.parent.value
        assertFalse("the alert stops", state.noiseAlertActive && state.pause == null)
    }

    // spec: parent-alerts/gentle-alerts-banner
    @Test
    fun theBannerSaysGentleAlertsAfterAPauseEndedInQuiet() {
        firstRunAndPair()
        openTheGentleWindow()
        assertShown(Device.PARENT, "gentle_alerts_banner")

        // The window runs out: the banner goes and noise alerts at the chosen setting again.
        val until = phones.parent.parent.value.softWindowUntilWallMs!!
        step(until - phones.wallMs() + 1_000)
        assertNull(phones.parent.parent.value.softWindowUntilWallMs)
        assertNotShown(Device.PARENT, "gentle_alerts_banner")
    }

    // spec: parent-alerts/pause-a-soft-alert
    @Test
    fun pausingARunningSoftAlertOnTheScreenStopsItAndRunsTenMinutes() {
        firstRunAndPair()
        raiseSoftAlert()

        tap(Device.PARENT, "alert_pause_button")
        step(0)

        assertPausedForTenMinutesWithoutTone()
    }

    // spec: parent-alerts/pause-a-soft-alert-from-the-notification
    @Test
    fun pausingARunningSoftAlertFromTheNotificationStopsItWithoutUnlocking() {
        firstRunAndPair()
        raiseSoftAlert()

        // The notification button is a broadcast to the real receiver (PauseNotificationTest).
        AlertActionReceiver.controllerProvider = { phones.parent }
        val context = ApplicationProvider.getApplicationContext<android.app.Application>()
        AlertActionReceiver().onReceive(context, Intent(AlertIntents.ACTION_PAUSE))
        step(0)

        assertPausedForTenMinutesWithoutTone()
    }

    private var endsBeforePause = 0

    /** A soft alert runs: vibration (and screen) started, the tone has not. */
    private fun raiseSoftAlert() {
        openTheGentleWindow()
        val tonesBefore = phones.parentWarningTones
        val vibrationsBefore = phones.parentVibrations
        phones.injectNoise()
        stepUntil("a soft alert starts", timeoutMs = 30_000) {
            phones.parent.parent.value.noiseAlertActive &&
                phones.parentVibrations > vibrationsBefore
        }
        assertEquals("no tone yet", tonesBefore, phones.parentWarningTones)
        endsBeforePause = phones.parentNoiseEnds
    }

    /** A pause ends through a quiet room: the core then opens the gentle-alert window. */
    private fun openTheGentleWindow() {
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
    }

    private fun assertPausedForTenMinutesWithoutTone() {
        val tones = phones.parentWarningTones
        val pause = phones.parent.parent.value.pause
        assertNotNull("the core runs a pause", pause)
        assertEquals("10 minutes", 10 * 60_000L, pause!!.untilWallMs - phones.wallMs())
        assertTrue("the alert stopped", phones.parentNoiseEnds > endsBeforePause)
        // The loud noise goes on, and the tone still never starts.
        step(60_000)
        assertEquals("the tone never starts", tones, phones.parentWarningTones)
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
