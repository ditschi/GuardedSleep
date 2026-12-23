package org.guardedsleep.app.ui

import java.util.TimeZone
import org.guardedsleep.app.ui.model.AddedClock
import org.guardedsleep.app.ui.model.AddedWhen
import org.guardedsleep.app.ui.model.addedWhen
import org.junit.Assert.assertEquals
import org.junit.Test

/** The add-time decision of the baby unit row, on the plain JVM (`baby-unit-invite` D7). */
class AddedWhenTest {
    private val utc = TimeZone.getTimeZone("UTC")
    private val hour = 3_600_000L
    private val midnight = 20_800L * 24 * hour

    private fun at(addedAt: Long?, now: Long) = addedWhen(AddedClock(addedAt, now, utc))

    @Test
    fun todayOnTheDayOfTheAdd() {
        assertEquals(AddedWhen.Today, at(midnight + 9 * hour, midnight + 20 * hour))
    }

    @Test
    fun yesterdayAcrossMidnightWithinTwentyFourHours() {
        assertEquals(AddedWhen.Yesterday, at(midnight + 22 * hour, midnight + 30 * hour))
    }

    @Test
    fun noneAfterTwentyFourHoursOrWithoutATime() {
        assertEquals(AddedWhen.None, at(midnight + 9 * hour, midnight + 33 * hour))
        assertEquals(AddedWhen.None, at(null, midnight))
    }

    @Test
    fun theZoneDecidesTheDay() {
        val berlin = TimeZone.getTimeZone("Europe/Berlin")
        // In Berlin 22:30 UTC is 23:30 and 23:30 UTC is already 00:30 of the next day.
        val clock =
            AddedClock(midnight + 22 * hour + hour / 2, midnight + 23 * hour + hour / 2, berlin)
        assertEquals(AddedWhen.Yesterday, addedWhen(clock))
        assertEquals(AddedWhen.Today, at(clock.addedAtMs, clock.nowMs))
    }
}
