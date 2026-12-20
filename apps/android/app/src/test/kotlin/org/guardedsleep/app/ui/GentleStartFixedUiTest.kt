@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/** The gentle start is fixed (`one-quiet-rule`): Settings offers no switch and no length. */
class GentleStartFixedUiTest : ShotBase() {
    private fun ComposeUiTest.showAlertsPage() {
        val c =
            FakeAppController(
                app = AppState(role = Role.PARENT, onboardingDone = true, paired = true),
                settings = SettingsState(),
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    SettingsScreen(
                        c,
                        SettingsCallbacks({}, {}, {}),
                        initialPage = SettingsPage.ALERTS,
                    )
                }
            }
        }
    }

    // No scenario: the setting is gone with `one-quiet-rule` design D2 (the gentle start is fixed).
    @Test
    fun theAlertsPageHasNoGentleSwitchNoExplainerAndNoLength() = runComposeUiTest {
        showAlertsPage()
        for (tag in listOf("soft_alert_switch", "soft_alert_explainer", "soft_alert_window_10")) {
            assertEquals("$tag is gone", 0, onAllNodes(hasTestTag(tag)).fetchSemanticsNodes().size)
        }
    }
}
