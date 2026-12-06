@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.AdaptVolumeSetting
import org.guardedsleep.app.ui.screens.MicPermissionPort
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The setting, its disclosure and the permission flow (`parent-alerts`, Android). */
class AdaptVolumeSettingTests : ShotBase() {
    private class Port(
        override var granted: Boolean = false,
        override var blockedForGood: Boolean = false,
        private val answer: Boolean = false,
    ) : MicPermissionPort {
        var requests = 0
        var openedSettings = 0

        override fun request(onResult: (Boolean) -> Unit) {
            requests++
            if (answer) granted = true
            onResult(answer)
        }

        override fun openSystemSettings() {
            openedSettings++
        }
    }

    private fun androidx.compose.ui.test.ComposeUiTest.show(c: FakeAppController, p: Port) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    val s by c.settings.collectAsState()
                    AdaptVolumeSetting(c, s, p)
                }
            }
        }

    @Test
    fun turningOnWithoutPermissionShowsTheDisclosureAndAsksOnce() = runComposeUiTest {
        // spec: parent-alerts/turn-on-without-permission
        val c = FakeAppController()
        val port = Port(answer = true)
        show(c, port)
        onNodeWithTag("adapt_volume_disclosure").performScrollTo().assertIsDisplayed()
        onNodeWithTag("adapt_volume_switch").performScrollTo().performClick()
        assertEquals(1, port.requests)
        assertTrue(c.settings.value.adaptStartVolume)
    }

    @Test
    fun aRefusalLeavesTheSettingOffWithANote() = runComposeUiTest {
        // spec: parent-alerts/turn-on-without-permission
        val c = FakeAppController()
        show(c, Port(answer = false))
        onNodeWithTag("adapt_volume_switch").performScrollTo().performClick()
        assertFalse(c.settings.value.adaptStartVolume)
        onNodeWithTag("adapt_volume_refused_note").assertIsDisplayed()
    }

    @Test
    fun doNotAskAgainShowsALinkToTheSystemSettingsAndAsksNoMore() = runComposeUiTest {
        // spec: parent-alerts/do-not-ask-again
        val c = FakeAppController()
        val port = Port(blockedForGood = true, answer = false)
        show(c, port)
        onNodeWithTag("adapt_volume_switch").performScrollTo().performClick()
        assertFalse(c.settings.value.adaptStartVolume)
        onNodeWithTag("adapt_volume_system_settings").performScrollTo().performClick()
        assertEquals(1, port.openedSettings)
        assertEquals(1, port.requests)
    }

    @Test
    fun aRevokedPermissionShowsThatTheMicrophoneIsNotAllowed() = runComposeUiTest {
        // spec: parent-alerts/permission-revoked-later-failure
        val c = FakeAppController(settings = SettingsState(adaptStartVolume = true))
        show(c, Port(granted = false))
        onNodeWithTag("adapt_volume_mic_not_allowed").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun turningTheSettingOffNeedsNoPermission() = runComposeUiTest {
        // spec: parent-alerts/turn-off
        val c = FakeAppController(settings = SettingsState(adaptStartVolume = true))
        val port = Port(granted = true)
        show(c, port)
        onNodeWithTag("adapt_volume_switch").performScrollTo().performClick()
        assertFalse(c.settings.value.adaptStartVolume)
        assertEquals(0, port.requests)
    }
}
