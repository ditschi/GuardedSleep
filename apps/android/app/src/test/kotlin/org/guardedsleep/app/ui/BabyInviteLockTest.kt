@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.LocalUnlockGate
import org.guardedsleep.app.ui.common.UnlockGate
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.ManageParentsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * "Add parent device" and the system lock screen (`parent-invite`): the entry is a plain gated
 * control, never one of the controls that work without an unlock, and the kiosk over the lock
 * screen does not carry it.
 */
class BabyInviteLockTest : ShotBase() {
    private class FakeGate(var locked: Boolean) : UnlockGate {
        var requests = 0
        private val pending = mutableListOf<() -> Unit>()

        override fun request(action: () -> Unit) {
            if (!locked) return action()
            requests++
            pending += action
        }

        fun unlock() {
            locked = false
            pending.toList().also { pending.clear() }.forEach { it() }
        }
    }

    private val app =
        AppState(role = Role.BABY, onboardingDone = true, paired = true, monitoring = true)

    private fun ComposeUiTest.list(c: FakeAppController, gate: FakeGate) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv, LocalUnlockGate provides gate) {
                GuardedSleepTheme(Theme.DARK) { ManageParentsScreen(c, onBack = {}) }
            }
        }

    // spec: parent-invite/baby-phone-without-a-screen-lock
    @Test
    fun withoutASecureLockTheEntryWorksAtOnce() = runComposeUiTest {
        val c = FakeAppController(app = app, baby = BabyMonitorState())
        val gate = FakeGate(locked = false)
        list(c, gate)
        onNodeWithTag("baby_add_parent").performClick()
        assertEquals(listOf("addParentDevice"), c.calls)
        assertEquals(0, gate.requests)
    }

    // spec: parent-invite/over-the-system-lock-screen-failure-guard
    @Test
    fun withASecureLockTheEntryAsksForTheUnlockFirst() = runComposeUiTest {
        val c = FakeAppController(app = app, baby = BabyMonitorState())
        val gate = FakeGate(locked = true)
        list(c, gate)
        onNodeWithTag("baby_add_parent").performClick()
        assertEquals(1, gate.requests)
        assertEquals(emptyList<String>(), c.calls)
        gate.unlock()
        assertEquals(listOf("addParentDevice"), c.calls)
    }

    // spec: parent-invite/over-the-system-lock-screen-failure-guard
    @Test
    fun theKioskOverTheLockScreenHasNoAddEntry() = runComposeUiTest {
        val c = FakeAppController(app = app, baby = BabyMonitorState(kioskLocked = true))
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides true,
                LocalUnlockGate provides FakeGate(locked = true),
            ) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) { BabyKioskScreen(c) }
            }
        }
        waitForIdle()
        onNodeWithTag("baby_add_parent").assertDoesNotExist()
        onNodeWithTag("baby_manage_parents").assertDoesNotExist()
    }
}
