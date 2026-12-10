@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertNotEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * The Quiet mode line on its three surfaces (`simplify-navigation` slice 6, `device-setup` "Quiet
 * mode explanation"): Settings > Quiet mode, the parent's meta line and the baby touch-wake detail,
 * and never a second line on the baby awake screen. Nodes are selected by id.
 */
class QuietExplainerTests : ShotBase() {
    private fun explainer(): String {
        val app = RuntimeEnvironment.getApplication()
        val id =
            app.resources.getIdentifier("native_ui_silence_explainer", "string", app.packageName)
        assertNotEquals("the string native_ui_silence_explainer exists", 0, id)
        return app.getString(id)
    }

    private val babyApp = AppState(role = Role.BABY, onboardingDone = true, paired = true)

    private fun ComposeUiTest.show(content: @androidx.compose.runtime.Composable () -> Unit) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) { content() }
            }
        }

    // spec: device-setup/parent-sees-quiet-mode
    @Test
    fun theParentMetaLineExplainsQuietMode() = runComposeUiTest {
        val parent =
            ParentMonitorState(
                link = LinkUi(phase = LinkPhase.CONNECTED),
                peer = PeerStatusUi(silence = SilenceStatus.SILENT),
            )
        show { ParentMonitorScreen(FakeAppController(parent = parent), {}) }
        onNodeWithTag("quiet_explainer").assertIsDisplayed().assertTextEquals(explainer())
    }

    @Test
    fun theQuietModePageInSettingsExplainsIt() = runComposeUiTest {
        show {
            SettingsScreen(
                FakeAppController(app = babyApp),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.SILENCE,
            )
        }
        onNodeWithTag("quiet_explainer").performScrollTo().assertTextEquals(explainer())
    }

    @Test
    fun theTouchWokenKioskDetailExplainsQuietMode() = runComposeUiTest {
        val baby =
            BabyMonitorState(
                link = LinkUi(phase = LinkPhase.CONNECTED),
                silenceApplied = true,
                kioskLocked = true,
            )
        show { BabyKioskScreen(FakeAppController(app = babyApp, baby = baby)) }
        onNodeWithTag("baby_kiosk").performTouchInput {
            down(center)
            up()
        }
        waitForIdle()
        onNodeWithTag("quiet_explainer").assertIsDisplayed().assertTextEquals(explainer())
    }

    // spec: device-setup/awake-screen-not-duplicated
    @Test
    fun theAwakeScreenKeepsItsOwnLineWithoutASecondOne() = runComposeUiTest {
        val baby =
            BabyMonitorState(link = LinkUi(phase = LinkPhase.CONNECTED), silenceApplied = true)
        show { BabyMonitorScreen(FakeAppController(app = babyApp, baby = baby), onSettings = {}) }
        onNodeWithTag("baby_silence").assertIsDisplayed()
        onNodeWithTag("quiet_explainer").assertDoesNotExist()
    }
}
