@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ConnectionPath
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Test

/**
 * `alpha-connection-model` 5.3, diagnostics: the connection path in the monitor's More sheet (web:
 * `diag_connection_path`). The media-blocked troubleshooter copy is `StatusAndAlertTests`.
 */
class ConnectionPathUiTests : ShotBase() {
    private fun ComposeUiTest.show(p: ParentMonitorState) {
        val c = FakeAppController(app = monitoringNursery, parent = p)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    ParentMonitorScreen(c, onSettings = {}, initialSheet = ParentSheet.MORE)
                }
            }
        }
    }

    @Test
    fun theSheetNamesHowTheLinkRuns() = runComposeUiTest {
        show(ParentMonitorState(link = Connected, connectionPath = ConnectionPath.RELAYED))
        onNodeWithTag("diag_connection_path").performScrollTo().assertIsDisplayed()
        onNodeWithTag("diag_connection_path")
            .assertTextEquals("Last connection: relayed through the server, encrypted")
    }

    @Test
    fun nothingShowsWithoutAPath() = runComposeUiTest {
        show(ParentMonitorState(link = Connected))
        onNodeWithTag("diag_connection_path").assertDoesNotExist()
    }
}
