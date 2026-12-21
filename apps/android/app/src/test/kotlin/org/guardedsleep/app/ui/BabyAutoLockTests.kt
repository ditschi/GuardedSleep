@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The unlocked baby screen locks itself after 30 s without a touch. The dev-only "keep awake"
 * switch (`DevSettingsState.keepAwake`) turns that off; it is off by default, so the emulator gate
 * and Maestro still see the lock, and release builds have no `devSettings` at all.
 */
class BabyAutoLockTests : ShotBase() {
    private class Dev(keepAwake: Boolean) : DevSettings {
        override val state: StateFlow<DevSettingsState> =
            MutableStateFlow(DevSettingsState(keepAwake = keepAwake))

        override fun setClassify(on: Boolean) = Unit

        override fun setKeepAwake(on: Boolean) = Unit

        override fun setKeepAudio(on: Boolean) = Unit

        override fun export() = Unit

        override fun deleteAll() = Unit

        override val review: StateFlow<ReviewState> = MutableStateFlow(ReviewState())

        override fun reviewOpen() = Unit

        override fun reviewClose() = Unit

        override fun play(base: String) = Unit

        override fun stopPlayback() = Unit

        override fun label(base: String, label: ReviewLabel) = Unit
    }

    /** Shows the screen, lets 31 s pass without a touch and tells whether it locked itself. */
    private fun ComposeUiTest.lockedAfterIdle(devSettings: DevSettings?): Boolean {
        var elapsed = ELAPSED
        val c =
            FakeAppController(
                app = BabyApp,
                baby = BabyMonitorState(link = Connected),
                devSettings = devSettings,
            )
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv.copy(ticking = true, elapsedNow = { elapsed })
            ) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) { BabyMonitorScreen(c, {}) }
            }
        }
        elapsed += 31_000
        mainClock.advanceTimeBy(2_000)
        waitForIdle()
        return "setKioskLocked:true" in c.calls
    }

    @Test
    fun theScreenLocksAfter30SecondsWhenThereIsNoDevSwitch() = runComposeUiTest {
        assertTrue(lockedAfterIdle(devSettings = null))
    }

    @Test
    fun theDebugKeepAwakeSwitchIsOffByDefaultSoTheScreenStillLocks() = runComposeUiTest {
        assertTrue(DevSettingsState().keepAwake.not())
        assertTrue(lockedAfterIdle(Dev(keepAwake = false)))
    }

    @Test
    fun keepAwakeOnKeepsTheScreenFromLocking() = runComposeUiTest {
        assertFalse(lockedAfterIdle(Dev(keepAwake = true)))
    }
}
