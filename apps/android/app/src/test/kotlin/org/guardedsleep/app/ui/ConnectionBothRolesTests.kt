@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.limitName
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/** Parent and baby connections side by side in Open at start, and the name limit. */
class ConnectionBothRolesTests : ShotBase() {
    @Test
    fun openAtStartOffersTheBabyDefaultNextToTheParentOnes() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp)
        show {
            SettingsScreen(
                c,
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        onNodeWithTag("settings_baby_default_1").performScrollTo().assertIsSelected().performClick()
        assertEquals("setDefaultConnection:BABY:1", c.calls.last())
    }

    @Test
    fun theNameLimitCountsCodePointsNotChars() {
        val emoji = "\uD83D\uDE34" // two chars, one code point
        assertEquals(emoji.repeat(30), limitName(emoji.repeat(30)))
        assertEquals(emoji.repeat(30), limitName(emoji.repeat(40)))
        assertEquals("a".repeat(30), limitName("a".repeat(31)))
    }
}
