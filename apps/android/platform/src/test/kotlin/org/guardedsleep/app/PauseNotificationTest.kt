package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The noise alert's notification offers Pause (`rework-noise-alerting` 5.1, `parent-alerts` "Pause
 * from the notification"): the button is a broadcast, so a locked phone stays locked.
 */
@RunWith(RobolectricTestRunner::class)
// API 33: before Android 14's full-screen-intent permission, so the path is open without a grant.
@Config(sdk = [33])
class PauseNotificationTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun noiseNotification(): Notification {
        manager.cancelAll()
        AlertController(app, FakeEntryPoints, role = { Role.PARENT })
            .noiseAlert(NoiseKind.NEW, probe = false)
        return shadowOf(manager).allNotifications.single()
    }

    // spec: parent-alerts/quiet-during-a-running-alert
    @Test
    fun theNoiseNotificationOffersPauseAsABroadcastThatNeedsNoUnlock() {
        val pause =
            noiseNotification().actions.orEmpty().firstOrNull {
                shadowOf(it.actionIntent).savedIntent.action == AlertIntents.ACTION_PAUSE
            }
        assertNotNull("the notification has no Pause action", pause)
        // A broadcast, not an activity: tapping it opens nothing over the lock screen.
        assertTrue(shadowOf(pause!!.actionIntent).isBroadcast)
        // The word the parent reads is Quiet (`one-quiet-rule`); the intent keeps its name.
        assertEquals("Quiet", pause.title.toString())
    }
}
