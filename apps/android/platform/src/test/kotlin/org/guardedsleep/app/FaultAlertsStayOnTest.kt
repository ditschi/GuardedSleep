package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import android.os.Vibrator
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.TonePlayer
import org.guardedsleep.app.alerts.ToneVoice
import org.guardedsleep.app.alerts.ToneVoiceFactory
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * "Fault alerts stay on" (`rework-noise-alerting`, `parent-alerts`): the level 3 connection alarm
 * and the critical battery alert run on the alarm channel (Do Not Disturb bypass) with sound and
 * vibration, whatever the alert setting, a pause or the soft window. The real [AlertController]
 * sits behind the real [ParentModel]; only the tone voices are faked.
 */
// sdk 30 like AlarmToneTest: the default SDK does not start on this JDK.
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [30])
class FaultAlertsStayOnTest {
    private class Voices : ToneVoiceFactory {
        class Voice : ToneVoice {
            var started = false
            var loop = false

            override fun start(loop: Boolean, onEnd: () -> Unit) {
                started = true
                this.loop = loop
            }

            override fun stop() {}
        }

        val made = mutableListOf<Voice>()

        override fun create(samples: ShortArray, rate: Int): ToneVoice = Voice().also { made += it }
    }

    private val app: Application = ApplicationProvider.getApplicationContext()
    private val nm = app.getSystemService(NotificationManager::class.java)
    private val realVibrator = app.getSystemService(Vibrator::class.java)
    private val vibrator = shadowOf(realVibrator)
    private val voices = Voices()
    private val clock = FakeClock()
    private val model =
        ParentModel(
            clock,
            AlertController(app, FakeEntryPoints, tones = TonePlayer(16_000, voices)),
            RecordingEffects(),
        ) {
            0.12
        }

    private fun levelThreeAlarm() {
        model.onStatus(status(LinkState.RECONNECTING, level = 3), clock.now)
        model.onEvent(LinkEvent.LinkLost(60_000u), clock.now)
        shadowOf(android.os.Looper.getMainLooper()).idle()
    }

    private fun criticalBattery() {
        model.onEvent(LinkEvent.LowBattery(4u, true), clock.now)
        shadowOf(android.os.Looper.getMainLooper()).idle()
    }

    private fun posted(): List<Notification> = shadowOf(nm).allNotifications

    private fun assertAlarm(label: String) {
        val alarms = posted().filter { it.channelId == AlertChannels.ALARM_LINK }
        assertTrue("$label: an alarm-channel notification", alarms.isNotEmpty())
        val channel = nm.getNotificationChannel(AlertChannels.ALARM_LINK)
        assertTrue("$label: Do Not Disturb bypass", channel.canBypassDnd())
        assertEquals(label, NotificationManager.IMPORTANCE_HIGH, channel.importance)
        assertTrue("$label: sound plays", voices.made.any { it.started })
        assertTrue("$label: the phone vibrates", vibrator.isVibrating)
    }

    private val settings =
        mapOf(
            "screen only" to AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(false, 0)),
            "vibrate only" to AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0)),
            "custom without sound" to
                AlertSettingUi(ChannelPlanUi(true, 30_000), ChannelPlanUi(false, 0)),
            "custom with sound" to
                AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(true, 60_000)),
        )

    // spec: parent-alerts/connection-lost-with-a-screen-only-setting-failure
    @Test
    fun theLevelThreeAlarmUsesTheAlarmChannelWithSoundAndVibrationWhateverTheSetting() {
        for ((name, setting) in settings) {
            nm.cancelAll()
            voices.made.clear()
            realVibrator.cancel()
            model.setAlertSetting(setting)
            levelThreeAlarm()
            assertAlarm("level 3, $name")
            model.onStatus(status(LinkState.CONNECTED), clock.now)
        }
    }

    // spec: parent-alerts/baby-battery-critical-during-a-pause-failure
    @Test
    fun theCriticalBatteryAlertUsesTheAlarmChannelWithSoundAndVibrationWhateverTheSetting() {
        for ((name, setting) in settings) {
            nm.cancelAll()
            voices.made.clear()
            realVibrator.cancel()
            model.setAlertSetting(setting)
            criticalBattery()
            assertAlarm("critical battery, $name")
        }
    }

    // spec: parent-alerts/connection-lost-during-a-pause-failure
    @Test
    fun theLevelThreeAlarmSoundsDuringAPause() {
        model.onEvent(
            LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null),
            clock.now,
        )
        levelThreeAlarm()
        assertAlarm("level 3 during a pause")
    }

    @Test
    fun theCriticalBatteryAlertSoundsDuringAPauseAndTheSoftWindow() {
        model.onEvent(
            LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null),
            clock.now,
        )
        criticalBattery()
        assertAlarm("critical battery during a pause")
        nm.cancelAll()
        voices.made.clear()
        realVibrator.cancel()
        model.onEvent(LinkEvent.SoftWindowOpened((clock.now.value + 600_000L).toULong()), clock.now)
        criticalBattery()
        assertAlarm("critical battery in the soft window")
    }

    @Test
    fun theLevelThreeAlarmSoundsInTheSoftWindow() {
        model.onEvent(LinkEvent.SoftWindowOpened((clock.now.value + 600_000L).toULong()), clock.now)
        levelThreeAlarm()
        assertAlarm("level 3 in the soft window")
    }
}
