package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.TonePlayer
import org.guardedsleep.app.alerts.ToneVoice
import org.guardedsleep.app.alerts.ToneVoiceFactory
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.guardedsleep_core.LinkEvent

/**
 * The notification re-alert for a watch (`add-watch-and-assistive-alerts` D0, D2, D3, requirement
 * "Notification re-alert"): the core decides when ([LinkEvent.NotificationRealertDue], timing in
 * `link/tests/notification_realert.rs`), the platform posts the notification again with alerting,
 * and local-only only when the setting is off.
 */
@RunWith(RobolectricTestRunner::class)
// API 33: before Android 14's full-screen-intent permission, so the path is open without a grant.
@Config(sdk = [33])
class WristAlertsTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)
    private val clock = FakeClock()

    private fun controller(wearables: Boolean = true): AlertController {
        manager.cancelAll()
        return AlertController(
            app,
            FakeEntryPoints,
            role = { Role.PARENT },
            // Level 3 starts the looping alarm tone: no real AudioTrack in Robolectric.
            tones = TonePlayer(16_000, SilentVoices),
            alertWearables = { wearables },
        )
    }

    private object SilentVoices : ToneVoiceFactory {
        override fun create(samples: ShortArray, rate: Int): ToneVoice =
            object : ToneVoice {
                override fun start(loop: Boolean, onEnd: () -> Unit) {}

                override fun stop() {}
            }
    }

    private fun noiseNotification(): Notification =
        shadowOf(manager).getNotification(NOISE_ID) ?: error("no noise notification is posted")

    private fun Notification.alerts(): Boolean = flags and Notification.FLAG_ONLY_ALERT_ONCE == 0

    private fun Notification.localOnly(): Boolean = flags and Notification.FLAG_LOCAL_ONLY != 0

    // spec: parent-alerts/wrist-alerted-at-every-step
    @Test
    fun everyRealertPostsTheNoiseNotificationAgainWithAlerting() {
        val alerts = controller()
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        var previous = noiseNotification()
        repeat(5) { index ->
            alerts.notificationRealert()
            val posted = noiseNotification()
            assertNotSame("re-alert $index posted nothing", previous, posted)
            assertTrue("re-alert $index is only-alert-once", posted.alerts())
            previous = posted
        }
    }

    // spec: parent-alerts/wrist-alerted-at-every-step
    @Test
    fun theModelPassesEveryCoreRealertOnToTheSink() {
        val sink = RecordingSink()
        val model = ParentModel(clock, sink, RecordingEffects()) { 0.12 }
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, false), clock.now)
        (0..4).forEach {
            model.onEvent(LinkEvent.NotificationRealertDue(1UL, it.toUByte()), clock.now)
        }
        assertEquals(5, sink.notificationRealerts)
    }

    // spec: parent-alerts/vibrate-only-alerts-the-wrist-at-the-same-steps
    @Test
    fun aRealertPostsTheSameWhateverTheSoundChannelsAre() {
        // The platform never looks at the preset: the core emits the same five events for every
        // preset, and each one posts with alerting.
        val alerts = controller()
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        alerts.vibrate()
        val before = noiseNotification()
        alerts.notificationRealert()
        assertNotSame(before, noiseNotification())
        assertTrue(noiseNotification().alerts())
    }

    // spec: parent-alerts/vibrate-first-alerts-the-wrist-before-the-sound
    @Test
    fun theFirstRealertComesWithTheAlertBeforeAnySoundChannelStarts() {
        val alerts = controller()
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        val before = noiseNotification()
        // No warning tone or volume step has played yet: only the re-alert index 0.
        alerts.notificationRealert()
        assertNotSame(before, noiseNotification())
        assertTrue(noiseNotification().alerts())
    }

    // spec: parent-alerts/reaction-stops-the-wrist-alerts
    @Test
    fun aReactionEndsTheNotificationSoALateRealertPostsNothing() {
        val alerts = controller()
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        alerts.notificationRealert()
        assertTrue("the re-alert posted with alerting", noiseNotification().alerts())
        alerts.noiseEnded()
        alerts.notificationRealert()
        assertEquals(
            "a re-alert after the end posts again: ${shadowOf(manager).allNotifications}",
            0,
            shadowOf(manager).allNotifications.size,
        )
    }

    // spec: parent-alerts/connection-alarm-re-alerts-per-level
    @Test
    fun theConnectionAlarmPostsAgainWithAlertingAtLevel2AndAtLevel3() {
        val alerts = controller()
        alerts.linkLost(downMs = 60_000)
        val level2 = shadowOf(manager).getNotification(LINK_ALARM_ID)
        assertNotNull("level 2 posts the alarm", level2)
        assertTrue("level 2 is only-alert-once", level2.alerts())
        alerts.linkState(LinkSnapshot(LinkPhase.RECONNECTING, 3, false, null))
        val level3 = shadowOf(manager).getNotification(LINK_ALARM_ID)
        assertNotSame("level 3 posted nothing new", level2, level3)
        assertTrue("level 3 is only-alert-once", level3.alerts())
    }

    // spec: parent-alerts/pause-from-the-watch-failure
    @Test
    fun theWatchesPauseIsTheNotificationsOwnBroadcastAndNeedsNoUndo() {
        val alerts = controller()
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        alerts.notificationRealert()
        // "No Undo" after a Pause during a running alert is pinned by PauseJourneyTest (app
        // module); here only the re-posted notification keeps the Pause broadcast the watch
        // mirrors.
        val pause =
            noiseNotification().actions.orEmpty().firstOrNull {
                shadowOf(it.actionIntent).savedIntent.action == AlertIntents.ACTION_PAUSE
            }
        assertNotNull("the re-posted notification lost its Pause action", pause)
        assertTrue(shadowOf(pause!!.actionIntent).isBroadcast)
    }

    // spec: parent-alerts/paired-devices-off-keeps-alerts-on-the-phone-failure
    @Test
    fun withTheSettingOffTheNotificationsStayOnThePhoneOnly() {
        val off = controller(wearables = false)
        off.noiseAlert(NoiseKind.NEW, probe = false)
        assertTrue("the noise notification is not local-only", noiseNotification().localOnly())
        off.linkLost(downMs = 60_000)
        assertTrue(
            "the connection alarm is not local-only",
            shadowOf(manager).getNotification(LINK_ALARM_ID).localOnly(),
        )
        val on = controller(wearables = true)
        on.noiseAlert(NoiseKind.NEW, probe = false)
        assertTrue("with the setting on it is local-only", !noiseNotification().localOnly())
    }

    private companion object {
        const val NOISE_ID = 2003
        const val LINK_ALARM_ID = 2002
    }
}
