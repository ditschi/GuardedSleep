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
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.media.AlarmAudioTrack
import org.guardedsleep.app.ui.model.AlarmTones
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

        /** The clip of every quiet voice, in the order they were created. */
        val clips = mutableListOf<PcmClip>()

        override fun createQuiet(clip: PcmClip): ToneVoice =
            Voice().also {
                quiet += it
                clips += clip
            }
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
    fun onlyTheUrgentChainToneVibratesOncePerTone() {
        val vibrator = shadowOf(app.getSystemService(Vibrator::class.java))
        val looper = shadowOf(android.os.Looper.getMainLooper())
        // A vibration is seen while it runs; letting the clock pass ends it, so each tone counts.
        fun vibrationsFor(tone: () -> Unit): Int {
            tone()
            idle()
            val vibrated = vibrator.isVibrating
            looper.idleFor(java.time.Duration.ofSeconds(10))
            return if (vibrated) 1 else 0
        }
        assertEquals("a soft tone never vibrates", 0, vibrationsFor { controller.chainTone(false) })
        assertEquals("the chime never vibrates", 0, vibrationsFor { controller.connectedChime() })
        val urgent =
            vibrationsFor { controller.chainTone(true) } +
                vibrationsFor { controller.chainTone(true) }
        assertEquals("one vibration per urgent tone", 2, urgent)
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

    // spec: connection-status/urgent-tone-ignores-the-tone-pair
    @Test
    fun theUrgentChainToneIsTheSameWhateverTonePairIsChosen() {
        fun urgentClip(pair: org.guardedsleep.app.ui.model.AlarmToneId): List<Short> {
            val v = Voices()
            AlertController(
                    app,
                    FakeEntryPoints,
                    tones = TonePlayer(16_000, v),
                    toneId = { pair },
                )
                .chainTone(urgent = true)
            idle()
            return v.clips.single().samples.toList()
        }
        val other = AlarmTones.IDS.first { it != AlarmTones.DEFAULT }
        assertEquals(urgentClip(AlarmTones.DEFAULT), urgentClip(other))
    }

    // spec: connection-status/prompt-as-heads-up-and-card
    @Test
    fun thePromptNotificationCarriesTheHeadlineAndBothActions() {
        controller.chainPrompt()
        idle()
        val prompt = shadowOf(nm).allNotifications.single { it.channelId == AlertChannels.PROMPT }
        assertEquals(
            app.getString(R.string.native_notif_prompt_title),
            prompt.extras.getString(android.app.Notification.EXTRA_TITLE),
        )
        assertEquals(2, prompt.actions.size)
    }
}
