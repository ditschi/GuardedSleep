package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import java.io.File
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.ui.model.Role
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The alarm conventions of the alert notifications (`add-watch-and-assistive-alerts` D4,
 * requirement "Alarm notification conventions"): assistive apps and Android's flash notifications
 * rely on the category, the importance and the public version, and local-only only bridges. These
 * are guards for built behaviour; they pin it against later changes.
 */
@RunWith(RobolectricTestRunner::class)
// API 33: before Android 14's full-screen-intent permission, so the path is open without a grant.
@Config(sdk = [33])
class AlarmConventionsTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun controller(wearables: Boolean): AlertController {
        manager.cancelAll()
        return AlertController(
            app,
            FakeEntryPoints,
            role = { Role.PARENT },
            alertWearables = { wearables },
        )
    }

    /** Both alarm notifications: the noise alert and the connection alarm. */
    private fun postBoth(wearables: Boolean): Map<String, Notification> {
        val alerts = controller(wearables)
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        alerts.linkLost(downMs = 60_000)
        return mapOf(
            AlertChannels.ALARM_NOISE to posted(NOISE_ID),
            AlertChannels.ALARM_LINK to posted(LINK_ALARM_ID),
        )
    }

    private fun posted(id: Int): Notification =
        shadowOf(manager).getNotification(id) ?: error("no notification with id $id is posted")

    private fun Notification.localOnly(): Boolean = flags and Notification.FLAG_LOCAL_ONLY != 0

    private fun Notification.title(): String? = extras.getString(Notification.EXTRA_TITLE)

    private fun en(vararg path: String): String {
        var node = JSONObject(File("../../../locales/en.json").readText())
        path.dropLast(1).forEach { node = node.getJSONObject(it) }
        return node.getString(path.last())
    }

    // spec: parent-alerts/alert-notification-follows-the-alarm-conventions
    @Test
    fun theAlarmNotificationsHaveTheAlarmCategoryAndTheHighestImportanceAndStayBridgeable() {
        for ((channel, n) in postBoth(wearables = true)) {
            assertEquals(channel, Notification.CATEGORY_ALARM, n.category)
            assertEquals(channel, Notification.PRIORITY_MAX, n.priority)
            assertEquals(
                channel,
                NotificationManager.IMPORTANCE_HIGH,
                manager.getNotificationChannel(channel).importance,
            )
            assertFalse("$channel is local-only with the setting on", n.localOnly())
        }
    }

    // spec: parent-alerts/alert-notification-follows-the-alarm-conventions
    @Test
    fun theLockScreenVersionShowsNoDetail() {
        for ((channel, n) in postBoth(wearables = true)) {
            val public = n.publicVersion
            assertNotNull("$channel has no public version", public)
            assertEquals(Notification.VISIBILITY_PRIVATE, n.visibility)
            // The title only, no text: a sound level or a battery value never reaches the lock
            // screen.
            assertEquals(channel, en("native", "notif", "publicTitle"), public.title())
            assertEquals(channel, null, public.extras.getCharSequence(Notification.EXTRA_TEXT))
        }
    }

    // spec: parent-alerts/alert-notification-follows-the-alarm-conventions
    @Test
    fun theLockScreenTextComesFromALocaleKeyTaggedCritical() {
        val patterns =
            JSONObject(File("../../../locales/critical.json").readText()).getJSONArray("patterns")
        val tagged =
            (0 until patterns.length()).map { patterns.getJSONObject(it).getString("pattern") }
        assertTrue(
            "native.notif.publicTitle is not tagged critical",
            "native.notif.publicTitle" in tagged,
        )
    }

    // spec: parent-alerts/phone-apps-still-see-alerts-with-the-setting-off-failure
    @Test
    fun withTheSettingOffNotificationListenersOnThePhoneStillSeeTheAlarmPosts() {
        postBoth(wearables = false)
        // The active list is what a NotificationListenerService on the phone is handed: local-only
        // only keeps a post off bridged devices, it never hides it from the phone's listeners.
        val seen = manager.activeNotifications.associateBy { it.id }
        for (id in listOf(NOISE_ID, LINK_ALARM_ID)) {
            val sbn = seen[id] ?: error("a listener does not see notification $id")
            assertEquals(Notification.CATEGORY_ALARM, sbn.notification.category)
            assertTrue("notification $id is not local-only", sbn.notification.localOnly())
        }
    }

    private companion object {
        const val NOISE_ID = 2003
        const val LINK_ALARM_ID = 2002
    }
}
