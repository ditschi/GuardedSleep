@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Test

/** The baby screen says in one line whether quiet mode is on, naming the parent when it did it. */
class BabySilenceLineTests : ShotBase() {
    private val on = BabyMonitorState(link = Connected, dndAccess = true, silenceApplied = true)

    /** Shows the baby screen for [state]: exactly one line [expected], and no second line. */
    private fun lineIs(state: BabyMonitorState, expected: String) = runComposeUiTest {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    BabyMonitorScreen(FakeAppController(app = BabyApp, baby = state), {})
                }
            }
        }
        onNodeWithTag("baby_silence").assertTextEquals(expected)
        onNodeWithTag("baby_silence_everyday").assertDoesNotExist()
    }

    // spec: audio-monitoring/silence-lost-during-the-night
    @Test
    fun theLineNamesTheParentWhenItTurnedQuietModeOn() =
        lineIs(
            on.copy(silenceByParent = true),
            "Quiet mode turned on by the parent device. Calls and messages stay silent until monitoring stops.",
        )

    // spec: audio-monitoring/quiet-mode-switched-on-at-the-baby-phone-itself
    @Test
    fun theLineIsPlainWhenTheBabyPhoneTurnedQuietModeOn() =
        lineIs(
            on,
            "Quiet mode is on. Calls and messages on this device stay silent until you stop monitoring.",
        )

    @Test
    fun theLineSaysQuietModeIsOffWhenItIsOff() =
        lineIs(on.copy(silenceApplied = false), "Quiet mode is off — this device may ring")
}
