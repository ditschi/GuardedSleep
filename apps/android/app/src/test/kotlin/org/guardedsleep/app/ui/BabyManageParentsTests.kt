@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The unlocked baby screen opens the list of its parent devices as an overlay (the Home list), and
 * monitoring is never touched on the way. The lock wins over the open list.
 */
class BabyManageParentsTests : ShotBase() {
    private fun AndroidComposeUiTest<ComponentActivity>.root(): FakeAppController {
        val c =
            FakeAppController(
                app = BabyApp.copy(permissionsIntroDone = true),
                baby = BabyMonitorState(link = Connected),
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        waitForIdle()
        return c
    }

    private fun AndroidComposeUiTest<ComponentActivity>.open() {
        onNodeWithTag("baby_manage_parents").performScrollTo().performClick()
        waitForIdle()
    }

    @Test
    fun entryOpensTheListAndBackReturnsWithoutStopping() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = root()
            open()
            onNodeWithTag("manage_parents_title").assertExists()
            onNodeWithTag("home_connections_baby").assertExists()
            onNodeWithTag("baby_monitor").assertDoesNotExist()
            onNodeWithTag("manage_parents_back").performClick()
            waitForIdle()
            onNodeWithTag("baby_monitor").assertExists()
            assertTrue(c.calls.none { it.startsWith("stop") })
        }

    @Test
    fun lockClosesTheListSoUnlockLandsOnTheBabyScreen() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = root()
            open()
            c.setKioskLocked(true)
            waitForIdle()
            onNodeWithTag("manage_parents_title").assertDoesNotExist()
            c.setKioskLocked(false)
            waitForIdle()
            onNodeWithTag("manage_parents_title").assertDoesNotExist()
            onNodeWithTag("baby_monitor").assertExists()
        }
}
