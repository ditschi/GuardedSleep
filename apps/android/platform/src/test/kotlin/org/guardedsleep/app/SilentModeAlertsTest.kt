package org.guardedsleep.app

import android.app.Application
import android.app.NotificationManager
import android.media.AudioAttributes
import android.media.AudioManager
import androidx.test.core.app.ApplicationProvider
import java.io.File
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.NoiseKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/** Silent mode and Do Not Disturb (`parent-alerts`): channels, alarm usage, the ringer mode. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class SilentModeAlertsTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val nm = app.getSystemService(NotificationManager::class.java)

    private fun source(path: String) = File("src/main/kotlin/org/guardedsleep/app/$path").readText()

    @Test
    fun theAlarmChannelsAndEveryAlarmPlayerUseTheAlarmUsage() {
        // spec: parent-alerts/phone-on-silent
        AlertChannels.ensure(app, null)
        for (id in listOf(AlertChannels.ALARM_NOISE, AlertChannels.ALARM_LINK)) {
            assertEquals(
                id,
                AudioAttributes.USAGE_ALARM,
                nm.getNotificationChannel(id).audioAttributes.usage,
            )
        }
        // The tones and chimes track, the noise playout (the libwebrtc audio device module, which
        // has no JVM seam) and the vibration are built with the alarm usage in source.
        assertTrue(
            "the engine builds the audio device module with the alarm attributes",
            "setAudioAttributes(alarmAudioAttributes())" in
                source("media/libwebrtc/LibWebRtcMediaEngine.kt"),
        )
        for (file in
            listOf(
                "media/AlarmAudioTrack.kt",
                "media/libwebrtc/AdmSetup.kt",
                "alerts/Haptics.kt",
            )) {
            assertTrue("$file uses USAGE_ALARM", "USAGE_ALARM" in source(file))
            // The soft output of the not-connected chain (quiet track and quiet vibration) is the
            // deliberate notification-volume user, in these two files only; the alarm usage stays
            // beside it.
            val forbidden =
                if (file in listOf("media/AlarmAudioTrack.kt", "alerts/Haptics.kt")) "RING|MEDIA"
                else "NOTIFICATION|RING|MEDIA"
            assertTrue(
                "$file uses no ring or notification stream",
                Regex("USAGE_($forbidden)").find(source(file)) == null,
            )
        }
    }

    @Test
    fun bothAlarmChannelsAreHighBypassDoNotDisturbAndSoundless() {
        // spec: parent-alerts/alert-channels-bypass-do-not-disturb
        AlertChannels.ensure(app, null)
        for (id in listOf(AlertChannels.ALARM_NOISE, AlertChannels.ALARM_LINK)) {
            val c = nm.getNotificationChannel(id)
            assertEquals(id, NotificationManager.IMPORTANCE_HIGH, c.importance)
            assertTrue("$id bypasses DND", c.canBypassDnd())
            assertNull("$id has no channel sound", c.sound)
            assertEquals(id, AudioAttributes.USAGE_ALARM, c.audioAttributes.usage)
        }
    }

    @Test
    fun aNoiseEventAndAConnectionAlarmLeaveTheRingerOnSilent() {
        // spec: parent-alerts/ringer-mode-untouched-failure
        val audio = app.getSystemService(AudioManager::class.java)
        audio.ringerMode = AudioManager.RINGER_MODE_SILENT
        val controller = AlertController(app, FakeEntryPoints)
        controller.noiseAlert(NoiseKind.NEW, probe = false)
        controller.noiseAlert(NoiseKind.CONTINUE, probe = false)
        controller.linkLost(downMs = 60_000)
        shadowOf(android.os.Looper.getMainLooper()).idle()
        assertTrue("the alarms ran", shadowOf(nm).allNotifications.isNotEmpty())
        assertEquals(AudioManager.RINGER_MODE_SILENT, audio.ringerMode)
        assertTrue(
            "no code path sets the ringer mode",
            "setRingerMode" !in source("alerts/AlertController.kt"),
        )
    }
}
