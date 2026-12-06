package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import java.util.TimeZone
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.guardedsleep_core.LinkEvent

/**
 * The missed alert notification (`rework-noise-alerting` 5.4, `parent-alerts` "Missed alert
 * notification"): the core says through `NoiseEnded.reacted` whether the parent reacted, the model
 * hands the platform the event's start time, the controller posts "Noise 03:02, no reaction".
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [30], qualifiers = "en-rGB")
class MissedAlertTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val nm = app.getSystemService(NotificationManager::class.java)
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val model = ParentModel(clock, sink, RecordingEffects()) { 0.12 }

    private fun runEvent(reacted: Boolean): Long {
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, false), clock.now)
        val started = clock.wall
        clock.advance(30_000)
        model.onEvent(
            LinkEvent.NoiseEnded(
                1UL,
                clock.elapsed.toULong() - 5_000UL,
                clock.elapsed.toULong(),
                reacted,
            ),
            clock.now,
        )
        return started
    }

    // spec: parent-alerts/unreacted-event-leaves-a-notification
    @Test
    fun anEventThatEndsWithoutAReactionHandsThePlatformItsStartTime() {
        val started = runEvent(reacted = false)
        assertEquals(listOf<Notice>(Notice.MissedAlert(started)), sink.notices)
    }

    // spec: parent-alerts/unreacted-event-leaves-a-notification
    @Test
    fun theControllerPostsNoiseWithTheTimeAndNoReaction() {
        val zone = TimeZone.getDefault()
        TimeZone.setDefault(TimeZone.getTimeZone("UTC"))
        try {
            val at0302 = (3 * 60 + 2) * 60_000L
            AlertController(app, FakeEntryPoints).notice(Notice.MissedAlert(at0302))
            shadowOf(android.os.Looper.getMainLooper()).idle()
            val all = shadowOf(nm).allNotifications
            assertEquals("one notification is posted", 1, all.size)
            val n: Notification = all.single()
            val text = n.extras.getCharSequence(Notification.EXTRA_TEXT).toString()
            val title = n.extras.getCharSequence(Notification.EXTRA_TITLE).toString()
            assertTrue("'$title' / '$text' names 03:02", "03:02" in title + text)
            assertTrue(
                "'$title' / '$text' says no reaction",
                "no reaction" in (title + text).lowercase(),
            )
        } finally {
            TimeZone.setDefault(zone)
        }
    }

    // spec: parent-alerts/reacted-event-leaves-none
    @Test
    fun anEventThePausedParentReactedToLeavesNoNotice() {
        runEvent(reacted = true)
        assertTrue(sink.notices.none { it is Notice.MissedAlert })
    }
}
