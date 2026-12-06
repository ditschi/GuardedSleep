package org.guardedsleep.app

import android.app.Application
import android.app.NotificationManager
import android.media.AudioAttributes
import android.os.Vibrator
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.PcmClip
import org.guardedsleep.app.alerts.TonePlayer
import org.guardedsleep.app.alerts.ToneVoice
import org.guardedsleep.app.alerts.ToneVoiceFactory
import org.guardedsleep.app.media.AlarmAudioTrack
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The output of the not-connected chain and the connection chime (`quiet-until-first-connection`
 * design §2): notifications never on a Do Not Disturb bypass channel, tones never on the alarm
 * stream. The real [AlertController]; only the tone voices are faked.
 */
// sdk 30 like FaultAlertsStayOnTest: the default SDK does not start on this JDK.
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [30])
class ChainOutputTest {
    private class Voices : ToneVoiceFactory {
        class Voice : ToneVoice {
            var started = false

            override fun start(loop: Boolean, onEnd: () -> Unit) {
                started = true
            }

            override fun stop() {}
        }

        val alarm = mutableListOf<Voice>()
        val quiet = mutableListOf<Voice>()

        override fun create(samples: ShortArray, rate: Int): ToneVoice =
            Voice().also { alarm += it }

        override fun createQuiet(clip: PcmClip): ToneVoice = Voice().also { quiet += it }
    }

    private val app: Application = ApplicationProvider.getApplicationContext()
    private val nm = app.getSystemService(NotificationManager::class.java)
    private val voices = Voices()
    private val controller =
        AlertController(app, FakeEntryPoints, tones = TonePlayer(16_000, voices))

    private fun idle() = shadowOf(android.os.Looper.getMainLooper()).idle()

    // spec: connection-status/no-do-not-disturb-bypass
    @Test
    fun theChainNotificationsNeverUseADoNotDisturbBypassChannel() {
        controller.notConnectedNotification(true)
        controller.chainTone(urgent = false)
        controller.chainTone(urgent = true)
        controller.chainPrompt()
        controller.connectedChime()
        idle()
        val posted = shadowOf(nm).allNotifications
        assertTrue("the persistent notification and the prompt are posted", posted.size >= 2)
        for (n in posted) {
            val channel = nm.getNotificationChannel(n.channelId)
            assertFalse("${n.channelId} must not bypass Do Not Disturb", channel.canBypassDnd())
            assertTrue(n.channelId != AlertChannels.ALARM_LINK)
            assertTrue(n.channelId != AlertChannels.ALARM_NOISE)
        }
        assertTrue(
            "no full-screen intent on the prompt",
            posted.all { it.fullScreenIntent == null },
        )
    }

    // spec: connection-status/vibration-with-the-urgent-tone-only
    @Test
    fun onlyTheUrgentChainToneVibrates() {
        val vibrator = shadowOf(app.getSystemService(Vibrator::class.java))
        controller.chainTone(urgent = false)
        idle()
        assertFalse("a soft tone never vibrates", vibrator.isVibrating)
        controller.chainTone(urgent = true)
        idle()
        assertTrue("the urgent tone vibrates once", vibrator.isVibrating)
    }

    // spec: connection-status/positive-tone-uses-the-soft-output
    @Test
    fun theChimeAndTheChainTonesPlayOnTheSoftOutputNotTheAlarmStream() {
        controller.chainTone(urgent = false)
        controller.chainTone(urgent = true)
        controller.connectedChime()
        idle()
        assertEquals("one voice per tone and chime", 3, voices.quiet.size)
        assertTrue(voices.quiet.all { it.started })
        assertTrue("nothing on the alarm stream", voices.alarm.isEmpty())
        assertEquals(AudioAttributes.USAGE_NOTIFICATION, AlarmAudioTrack.QUIET_USAGE)
    }
}
