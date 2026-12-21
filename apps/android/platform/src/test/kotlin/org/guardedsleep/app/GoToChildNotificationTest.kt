package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The noise alert's notification offers "I'm going to the child" only while the sink is told it is
 * offered (`one-quiet-rule`, `parent-alerts`); like Quiet it is a broadcast, so a locked device
 * stays locked.
 */
@RunWith(RobolectricTestRunner::class)
// API 33: before Android 14's full-screen-intent permission, so the path is open without a grant.
@Config(sdk = [33])
class GoToChildNotificationTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun noiseNotification(goOffered: Boolean): Notification {
        manager.cancelAll()
        val alerts = AlertController(app, FakeEntryPoints, role = { Role.PARENT })
        alerts.childGoOffered(goOffered)
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        return shadowOf(manager).allNotifications.single()
    }

    private fun Notification.goAction() =
        actions.orEmpty().firstOrNull {
            shadowOf(it.actionIntent).savedIntent.action == AlertIntents.ACTION_GO_TO_CHILD
        }

    // spec: parent-alerts/the-other-parent-goes-to-the-child
    @Test
    fun theNotificationOffersGoingAsABroadcastThatNeedsNoUnlock() {
        val go = noiseNotification(goOffered = true).goAction()

        assertNotNull("the notification has no go action", go)
        assertTrue(shadowOf(go!!.actionIntent).isBroadcast)
    }

    // spec: parent-alerts/with-the-child-while-no-alert-runs
    @Test
    fun theNotificationOffersNoGoingWhenItIsNotOffered() {
        assertNull(noiseNotification(goOffered = false).goAction())
    }
}
