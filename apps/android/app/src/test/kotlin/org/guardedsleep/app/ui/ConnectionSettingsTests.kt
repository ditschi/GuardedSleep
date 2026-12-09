@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/** Settings -> Open at start for a parent: the automatic start connection. */
class ConnectionSettingsTests : ShotBase() {
    @Test
    fun openAtStartMarksTheAutomaticStartConnectionAndCanClearOrChangeIt() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp)
        show {
            SettingsScreen(
                c,
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        onNodeWithTag("settings_auto_none").performScrollTo().assertIsNotSelected()
        onNodeWithTag("settings_connection_default_1").performScrollTo().assertIsSelected()
        onNodeWithTag("settings_connection_default_2").performScrollTo().performClick()
        assertEquals("setDefaultConnection:PARENT:2", c.calls.last())
        onNodeWithTag("settings_auto_none").performScrollTo().performClick()
        assertEquals("clearDefaultConnection:PARENT", c.calls.last())
        onNodeWithTag("settings_auto_none").assertIsSelected()
    }
}
