package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import android.app.NotificationManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.OtherChildStateUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The notification about the other parent's child state (`one-quiet-rule`, `parent-alerts` "The
 * lock screen shows no name"): private visibility, a public version without a name, and the name
 * only in the unlocked version.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [33])
class OtherChildStateNotificationTest {
    private val app: Application = ApplicationProvider.getApplicationContext()
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun Notification.titleText() =
        extras.getCharSequence(Notification.EXTRA_TITLE).toString()

    // spec: parent-alerts/the-lock-screen-shows-no-name
    @Test
    fun theLockScreenVersionSaysTheOtherParentAndNeverTheName() {
        manager.cancelAll()
        val alerts = AlertController(app, FakeEntryPoints, role = { Role.PARENT })
        alerts.otherChild(OtherChildStateUi(ChildModeUi.VISIT, "Anna"))
        val posted = shadowOf(manager).allNotifications.single()

        assertEquals(Notification.VISIBILITY_PRIVATE, posted.visibility)
        val public = posted.publicVersion
        assertEquals("The other parent is with the child", public.titleText())
        assertFalse("no name on the lock screen", public.titleText().contains("Anna"))
        assertTrue("the name shows after unlock", posted.titleText().contains("Anna"))
    }

    // spec: parent-alerts/the-lock-screen-shows-no-name
    @Test
    fun theNoticeGoesWhenTheStateEnds() {
        val alerts = AlertController(app, FakeEntryPoints, role = { Role.PARENT })
        alerts.otherChild(OtherChildStateUi(ChildModeUi.VISIT, "Anna"))
        alerts.otherChild(null)
        assertTrue(shadowOf(manager).allNotifications.isEmpty())
    }
}
