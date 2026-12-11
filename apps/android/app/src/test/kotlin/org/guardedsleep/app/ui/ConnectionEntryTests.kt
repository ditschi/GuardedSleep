@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/** Scanning and choosing another connection on entry (`device-setup` scenarios). */
class ConnectionEntryTests : ShotBase() {
    @Test
    fun theEmptyParentHomeOpensTheScanScreenOnceAndTheButtonWorks() = runComposeUiTest {
        val c = FakeAppController(app = noConnectionsApp)
        var scanned by mutableStateOf(false)
        show { HomeScreen(c, {}, autoScanned = scanned, onAutoScanned = { scanned = true }) }
        waitForIdle()
        assertEquals(listOf("startPairing"), c.calls)
        onNodeWithTag("home_role_card_parent").assertIsDisplayed()
        onNodeWithTag("home_new_pairing_parent").performClick()
        assertEquals(listOf("startPairing", "setUpNewDevices:PARENT"), c.calls)
    }

    @Test
    fun theEmptyParentGoesThroughTheScanScreenAndBackWithoutRescanning() = runComposeUiTest {
        val c = FakeAppController(app = noConnectionsApp)
        setContent {
            // Camera denied: the paste view, so no native scanner library is needed on the JVM.
            CompositionLocalProvider(LocalUiEnv provides TestEnv.copy(cameraGranted = false)) {
                GuardedSleepRoot(c)
            }
        }
        waitForIdle()
        assertEquals(listOf("startPairing"), c.calls)
        onNodeWithTag("parent_pair").assertIsDisplayed()
        c.cancelPairing()
        waitForIdle()
        onNodeWithTag("home_role_card_parent").assertIsDisplayed()
        onNodeWithTag("home_new_pairing_parent").assertIsDisplayed()
        assertEquals(listOf("startPairing", "cancelPairing"), c.calls)
    }

    private fun autoStartedRoot(parent: ParentMonitorState) =
        FakeAppController(
            app = twoConnectionsApp.copy(monitoring = true, autoStarted = true),
            parent = parent,
        )

    @Test
    fun chooseAnotherIsAButtonBeforeVerifyAndLandsOnTheList() = runComposeUiTest {
        val c = autoStartedRoot(ParentMonitorState(link = link(LinkPhase.CONNECTING)))
        setContent { CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) } }
        onNodeWithTag("menu_choose_other_connection").assertDoesNotExist()
        onNodeWithTag("parent_choose_other_connection").performScrollTo().performClick()
        assertEquals("chooseAnotherConnection", c.calls.last())
        waitForIdle()
        onNodeWithTag("home_connections_parent").performScrollTo().assertIsDisplayed()
        onNodeWithTag("connection_row_parent_2").assertExists()
    }

    @Test
    fun chooseAnotherIsAMenuEntryWithConfirmationAfterVerify() = runComposeUiTest {
        val c = autoStartedRoot(ParentMonitorState(link = Connected))
        setContent { CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) } }
        onNodeWithTag("parent_choose_other_connection").assertDoesNotExist()
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("menu_choose_other_connection").performClick()
        onNodeWithTag("dialog_choose_other").assertIsDisplayed()
        assertEquals(emptyList<String>(), c.calls)
        onNodeWithTag("dialog_choose_other_confirm").performClick()
        assertEquals("chooseAnotherConnection", c.calls.last())
        waitForIdle()
        onNodeWithTag("home_connections_parent").performScrollTo().assertIsDisplayed()
        onNodeWithTag("connection_row_parent_2").assertExists()
    }
}
