package org.guardedsleep.app.ui

import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.common.lastUsedText
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The wording of the last-used line, in English. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LastUsedWordingTest {
    private val today = 20_800

    private fun line(day: Int?) =
        lastUsedText(
            ApplicationProvider.getApplicationContext<android.app.Application>().resources,
            day,
            today,
        )

    // spec: device-setup/last-used-wording
    @Test
    fun wordsTodayYesterdayDaysAgoAndNever() {
        assertEquals("Used today", line(today))
        assertEquals("Used yesterday", line(today - 1))
        assertEquals("Last used 12 days ago", line(today - 12))
        assertEquals("Never used", line(null))
    }
}
