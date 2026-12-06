package org.guardedsleep.app

import android.app.Application
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowPowerManager
import uniffi.guardedsleep_core.LinkEvent

/** The CPU wake lock of a noise alert (`parent-alerts` "Alert sequence"). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class AlertWakeLockTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val controller = AlertController(app, FakeEntryPoints)

    private fun idle(ms: Long = 0) {
        shadowOf(Looper.getMainLooper()).idleFor(ms, TimeUnit.MILLISECONDS)
    }

    private fun held(): Boolean = ShadowPowerManager.getLatestWakeLock()?.isHeld == true

    @Test
    fun theCpuStaysAwakeForTheWholeAlert() {
        // The screen part of the scenario is in AlertScreenOnTest (app).
        controller.noiseAlert(NoiseKind.NEW, probe = false)
        idle()
        assertNotNull("the alert takes a wake lock", ShadowPowerManager.getLatestWakeLock())
        assertTrue("held at the alert start", held())
        for (minute in 1..5) {
            idle(60_000)
            controller.noiseAlert(NoiseKind.CONTINUE, probe = false)
            assertTrue("still held after $minute min of noise", held())
        }
    }

    @Test
    fun theWakeLockIsReleasedWhenTheAlertEnds() {
        // spec: parent-alerts/wake-lock-released-at-the-alert-end
        controller.noiseAlert(NoiseKind.NEW, probe = false)
        idle()
        assertTrue("held during the alert", held())
        controller.noiseEnded()
        idle()
        assertFalse("released when the alert ends", held())
    }

    @Test
    fun theWakeLockIsReleasedWhenTheParentPauses() {
        // spec: parent-alerts/wake-lock-released-at-the-alert-end
        val clock = FakeClock()
        val model = ParentModel(clock, controller, RecordingEffects()) { 0.12 }
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, false), clock.now)
        idle()
        assertTrue("held during the alert", held())
        model.onEvent(
            LinkEvent.PauseStarted(
                untilMs = (clock.now.value + 600_000L).toULong(),
                undoUntilMs = null,
            ),
            clock.now,
        )
        idle()
        assertFalse("released when the parent pauses", held())
    }
}
