package org.guardedsleep.app

import android.app.Application
import android.app.Notification
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The dev reminder line of the monitoring notification (`spike-sound-classification`). */
@RunWith(RobolectricTestRunner::class)
class DevReminderLineTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private fun notifier() = StatusNotifier(app, FakeEntryPoints) { null }

    @Test
    @Config(sdk = [30], qualifiers = "en")
    fun theLineShowsWhileClassifying() {
        // spec: sound-classification/reminder-line-while-classifying
        val n = notifier().build(Role.BABY, LinkUi(), extraLine = "Dev: classifying noise")
        assertEquals("Dev: classifying noise", n.extras.getString(Notification.EXTRA_SUB_TEXT))
    }

    @Test
    @Config(sdk = [30], qualifiers = "en")
    fun noLineWithoutTheReminder() {
        assertNull(
            notifier().build(Role.BABY, LinkUi()).extras.getString(Notification.EXTRA_SUB_TEXT)
        )
    }
}
