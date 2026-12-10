package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The parent's monitoring notification says the state and that monitoring continues when the app is
 * closed (`simplify-navigation` slice 6, `connection-status` "Monitoring notification text").
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class ParentNotificationTextTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private fun text(n: Notification) = n.extras.getString(Notification.EXTRA_TEXT).orEmpty()

    private fun continues(): String {
        val id =
            app.resources.getIdentifier(
                "native_notif_continues_when_closed",
                "string",
                app.packageName,
            )
        assertNotEquals("the string native_notif_continues_when_closed exists", 0, id)
        return app.getString(id)
    }

    private fun parentNotification(link: LinkUi) =
        StatusNotifier(app, FakeEntryPoints) { null }.build(Role.PARENT, link)

    // spec: connection-status/reconnecting-in-the-background
    @Test
    fun aReconnectingParentSaysSoAndThatMonitoringContinuesWhenTheAppIsClosed() {
        val link = LinkUi(phase = LinkPhase.RECONNECTING)
        val shown = text(parentNotification(link))
        assertTrue(shown, shown.contains(app.getString(StatusNotifier.parentText(link))))
        assertTrue(shown, shown.contains(continues()))
    }

    @Test
    fun everyStateOfTheParentNotificationCarriesTheContinuesLine() {
        for (phase in LinkPhase.entries) {
            val link = LinkUi(phase = phase)
            val shown = text(parentNotification(link))
            assertTrue(
                "$phase: $shown",
                shown.contains(app.getString(StatusNotifier.parentText(link))),
            )
            assertTrue("$phase: $shown", shown.contains(continues()))
        }
    }

    @Test
    fun theBabyNotificationKeepsItsOwnTextWithoutTheContinuesLine() {
        val shown = text(StatusNotifier(app, FakeEntryPoints) { null }.build(Role.BABY, LinkUi()))
        assertEquals(
            app.getString(org.guardedsleep.app.contract.R.string.native_notif_baby_monitoring),
            shown,
        )
    }
}
