package org.guardedsleep.app

import android.app.Application
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import java.time.Duration
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.ScreenFlash
import org.guardedsleep.app.alerts.TonePlayer
import org.guardedsleep.app.alerts.ToneVoice
import org.guardedsleep.app.alerts.ToneVoiceFactory
import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The screen flash option (`rework-noise-alerting` 5.4, `parent-alerts` "Screen flash option"): an
 * opt-in, off by default, that flashes the screen while a noise alert or a fault alert runs.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [30])
class ScreenFlashTest {
    private class FakeFlash : ScreenFlash {
        val states = mutableListOf<Boolean>()

        override fun set(lit: Boolean) {
            states += lit
        }
    }

    /** No real AudioTrack in a JVM test: the tones start nothing. */
    private object SilentVoices : ToneVoiceFactory {
        override fun create(samples: ShortArray, rate: Int): ToneVoice =
            object : ToneVoice {
                override fun start(loop: Boolean, onEnd: () -> Unit) {}

                override fun stop() {}
            }
    }

    private val app: Application = ApplicationProvider.getApplicationContext()
    private val torch = FakeFlash()

    private fun controller(enabled: Boolean) =
        AlertController(
            app,
            FakeEntryPoints,
            tones = TonePlayer(16_000, SilentVoices),
            screenFlash = torch,
            flashEnabled = { enabled },
        )

    private fun run(ms: Long) = shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(ms))

    // spec: parent-alerts/flash-on-an-alert
    @Test
    fun theFlashBlinksWhileANoiseAlertRunsAndStopsWhenItEnds() {
        val controller = controller(enabled = true)
        controller.noiseAlert(NoiseKind.NEW, probe = false, snoozed = false)
        run(3_000)
        assertTrue("the torch lit while the alert ran", true in torch.states)
        assertTrue("and went dark again in between", false in torch.states)
        controller.noiseEnded()
        run(100)
        assertFalse("the torch is off after the alert", torch.states.last())
        val count = torch.states.size
        run(5_000)
        assertTrue("no flashing after the alert", torch.states.size == count)
    }

    // spec: parent-alerts/flash-on-an-alert
    @Test
    fun theFlashIsOffUnlessTheParentTurnedItOn() {
        val controller = controller(enabled = false)
        controller.noiseAlert(NoiseKind.NEW, probe = false, snoozed = false)
        controller.linkLost(downMs = 60_000)
        run(3_000)
        assertTrue("the torch was never used: ${torch.states}", torch.states.isEmpty())
    }

    // spec: parent-alerts/flash-on-an-alert
    @Test
    fun theFlashAlsoAccompaniesAFaultAlert() {
        val controller = controller(enabled = true)
        controller.linkState(LinkSnapshot(LinkPhase.RECONNECTING, 3, false, null))
        controller.linkLost(downMs = 60_000)
        run(3_000)
        assertTrue("the torch lit for the connection alarm", true in torch.states)
    }
}
