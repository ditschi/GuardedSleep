@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.ConnectionRow
import org.guardedsleep.app.ui.screens.ConnectionRowActions
import org.guardedsleep.app.ui.screens.ConnectionRowSpec
import org.guardedsleep.app.ui.screens.RowDialogs
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The add time on a baby unit's parent device row (`baby-unit-invite`, D7). The clock is the test
 * env's (2026-10-20 02:14 UTC); the English master copy.
 */
class AddedLineTests : ShotBase() {
    private val hourMs = 3_600_000L
    private val today = (WALL / 86_400_000L).toInt()

    private fun assertLine(expected: String, agoMs: Long?, usedDays: Int? = null) =
        runComposeUiTest {
            val row =
                ConnectionUi(
                    ConnectionId("2"),
                    "Grandma",
                    false,
                    false,
                    lastUsedDay = usedDays?.let { today - it },
                    addedAtMs = agoMs?.let { WALL - it },
                )
            show {
                ConnectionRow(
                    ConnectionRowSpec(Role.BABY, row, "Grandma", today),
                    ConnectionRowActions(RowDialogs(), {}, {}),
                )
            }
            // The JDK's short time may hold a narrow no-break space before "AM"/"PM".
            val shown = onNodeWithTag("connection_last_used_baby_2").fetchSemanticsNode()
            val text = shown.config[SemanticsProperties.Text].joinToString("") { it.text }
            assertEquals(expected, text.replace('\u202f', ' '))
        }

    // spec: link-supervision/added-tonight
    @Test
    fun aDeviceAddedAMinuteAgoSaysAddedTodayAtThatTime() =
        assertLine("Added today at 2:13 AM", 60_000)

    // spec: link-supervision/added-tonight
    @Test
    fun afterMidnightTheSameAddSaysAddedYesterdayAtThatTime() =
        assertLine("Added yesterday at 7:31 PM", 6 * hourMs + 43 * 60_000)

    // spec: link-supervision/added-tonight
    @Test
    fun after24HoursTheUsualLastUsedLineReturns() =
        assertLine("Used yesterday", 25 * hourMs, usedDays = 1)

    @Test
    fun aRowThatWasNotAddedDuringMonitoringKeepsTheUsualLine() = assertLine("Never used", null)
}
