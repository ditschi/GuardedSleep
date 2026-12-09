package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import android.os.PowerManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.PcmClip
import org.guardedsleep.app.alerts.TonePlayer
import org.guardedsleep.app.alerts.ToneVoice
import org.guardedsleep.app.alerts.ToneVoiceFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * `baby-hub-five-parents` slice 4 (red): the one "places full" notification: soft tone, a normal
 * channel that never bypasses Do Not Disturb (screen off included), kept until OK, and a text that
 * names no connection. The real [AlertController]; only the tone voices are faked.
 */
// sdk 30 like ChainOutputTest: the default SDK does not start on this JDK.
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [30])
class PlacesFullNotificationTest {
    private class Voices : ToneVoiceFactory {
        class Voice : ToneVoice {
            override fun start(loop: Boolean, onEnd: () -> Unit) {}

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

    private fun copy(resource: String): String {
        val id = app.resources.getIdentifier(resource, "string", app.packageName)
        assertTrue("string resource $resource is missing", id != 0)
        return app.getString(id)
    }

    // spec: connection-status/grandma-is-told-she-is-not-listening
    @Test
    fun oneNotificationWithTheSoftToneAndNoConnectionName() {
        controller.placesFullNotification(true)
        idle()
        val posted = shadowOf(nm).allNotifications
        assertEquals("exactly one notification", 1, posted.size)
        val n = posted.single()
        assertEquals("the soft tone, once", 1, voices.quiet.size)
        assertTrue("nothing on the alarm stream", voices.alarm.isEmpty())
        val text = n.extras.getCharSequence(Notification.EXTRA_TEXT).toString()
        assertEquals(copy("native_ui_parent_places_full_notification"), text)
        assertFalse(
            "no auto cancel: it stays until OK",
            n.flags and Notification.FLAG_AUTO_CANCEL != 0,
        )
        assertEquals("no timeout", 0L, n.timeoutAfter)
    }

    // spec: connection-status/screen-off-at-the-start
    @Test
    fun theNotificationNeverBypassesDoNotDisturbEvenWithTheScreenOff() {
        shadowOf(app.getSystemService(PowerManager::class.java)).setIsInteractive(false)
        controller.placesFullNotification(true)
        idle()
        val posted = shadowOf(nm).allNotifications
        assertEquals("one notification with the screen off", 1, posted.size)
        val n = posted.single()
        val channel = nm.getNotificationChannel(n.channelId)
        assertFalse("must not bypass Do Not Disturb", channel.canBypassDnd())
        assertTrue(
            n.channelId != AlertChannels.ALARM_LINK && n.channelId != AlertChannels.ALARM_NOISE
        )
        assertTrue("no full-screen intent", n.fullScreenIntent == null)
    }

    // spec: connection-status/after-ok
    @Test
    fun okTakesTheNotificationAway() {
        controller.placesFullNotification(true)
        idle()
        assertEquals("posted first", 1, shadowOf(nm).allNotifications.size)
        controller.placesFullNotification(false)
        idle()
        assertTrue(shadowOf(nm).allNotifications.isEmpty())
    }
}
