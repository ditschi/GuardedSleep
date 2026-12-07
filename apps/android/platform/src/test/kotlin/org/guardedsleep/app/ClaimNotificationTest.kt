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
 * The noise alert's notification offers the going-to-the-baby claim only while the sink is told it
 * is offered (`multi-parent-pairings` 7.3, `parent-alerts` "Going-to-the-baby claim"); like Pause
 * it is a broadcast, so a locked phone stays locked.
 */
@RunWith(RobolectricTestRunner::class)
// API 33: before Android 14's full-screen-intent permission, so the path is open without a grant.
@Config(sdk = [33])
class ClaimNotificationTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun noiseNotification(claimOffered: Boolean): Notification {
        manager.cancelAll()
        val alerts = AlertController(app, FakeEntryPoints, role = { Role.PARENT })
        alerts.claimOffered(claimOffered)
        alerts.noiseAlert(NoiseKind.NEW, probe = false)
        return shadowOf(manager).allNotifications.single()
    }

    private fun Notification.claimAction() =
        actions.orEmpty().firstOrNull {
            shadowOf(it.actionIntent).savedIntent.action == AlertIntents.ACTION_CLAIM
        }

    // spec: parent-alerts/claim-from-the-lock-screen
    @Test
    fun theNotificationOffersTheClaimAsABroadcastThatNeedsNoUnlock() {
        val claim = noiseNotification(claimOffered = true).claimAction()

        assertNotNull("the notification has no claim action", claim)
        assertTrue(shadowOf(claim!!.actionIntent).isBroadcast)
    }

    // spec: parent-alerts/single-parent-connected
    @Test
    fun theNotificationOffersNoClaimWhenItIsNotOffered() {
        assertNull(noiseNotification(claimOffered = false).claimAction())
    }
}
