@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.runComposeUiTest
import java.util.TimeZone
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeFailure
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome
import org.guardedsleep.app.ui.model.SmartHomeUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Settings › Advanced › Smart home (`alert-outputs`): the screen over contract models only. */
class SmartHomeSettingsTests : ShotBase() {
    private val parentApp =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, monitoring = true)

    private fun ComposeUiTest.show(c: FakeAppController, zone: TimeZone = TestEnv.zone) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv.copy(zone = zone)) {
                GuardedSleepTheme(Theme.DARK) {
                    SettingsScreen(
                        c,
                        SettingsCallbacks({}, {}, {}),
                        initialPage = SettingsPage.ADVANCED,
                    )
                }
            }
        }

    private fun controller(home: SmartHomeUi = SmartHomeUi(), available: Boolean = true) =
        FakeAppController(
            app = parentApp,
            settings =
                SettingsState(advancedEnabled = true, smartHome = home.copy(available = available)),
        )

    @Test
    fun theSectionIsHiddenWithoutAParentPairingAndShownWithOne() = runComposeUiTest {
        show(controller(available = false))
        onNodeWithTag("smart_home_webhook_url").assertDoesNotExist()
    }

    @Test
    fun theSectionIsShownOnADeviceWithAParentPairing() = runComposeUiTest {
        show(controller(available = true))
        onNodeWithTag("smart_home_webhook_url").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun theWebhookIsSavedAndCanBeRemoved() = runComposeUiTest {
        val c = controller()
        show(c)
        onNodeWithTag("smart_home_webhook_remove").assertDoesNotExist()
        onNodeWithTag("smart_home_webhook_url")
            .performScrollTo()
            .performTextInput("http://192.168.1.20:8123/hook")
        onNodeWithTag("smart_home_webhook_save").performScrollTo().performClick()
        waitForIdle()
        assertEquals("http://192.168.1.20:8123/hook", c.settingsFlow.value.smartHome.webhookUrl)
        onNodeWithTag("smart_home_webhook_remove").performScrollTo().performClick()
        waitForIdle()
        assertEquals(null, c.settingsFlow.value.smartHome.webhookUrl)
    }

    @Test
    fun anMqttHostOutsideTheHomeNetworkIsSavedOnlyAfterTheWarningIsConfirmed() = runComposeUiTest {
        val c = controller().apply { warnHost = "broker.example.org" }
        show(c)
        onNodeWithTag("smart_home_mqtt_host")
            .performScrollTo()
            .performTextInput("broker.example.org")
        onNodeWithTag("smart_home_mqtt_save").performScrollTo().performClick()
        waitForIdle()
        onNodeWithTag("smart_home_warning").performScrollTo().assertIsDisplayed()
        onNodeWithTag("smart_home_warning_host").assertTextContains("broker.example.org")
        assertEquals(null, c.settingsFlow.value.smartHome.mqtt)
        onNodeWithTag("smart_home_warning_confirm").performScrollTo().performClick()
        waitForIdle()
        assertEquals("broker.example.org", c.settingsFlow.value.smartHome.mqtt?.host)
        assertTrue(c.calls.last().endsWith(":broker.example.org"))
        onNodeWithTag("smart_home_warning").assertDoesNotExist()
    }

    @Test
    fun cancellingTheWarningSavesNothing() = runComposeUiTest {
        val c = controller().apply { warnHost = "broker.example.org" }
        show(c)
        onNodeWithTag("smart_home_mqtt_host")
            .performScrollTo()
            .performTextInput("broker.example.org")
        onNodeWithTag("smart_home_mqtt_save").performScrollTo().performClick()
        waitForIdle()
        onNodeWithTag("smart_home_warning_cancel").performScrollTo().performClick()
        waitForIdle()
        onNodeWithTag("smart_home_warning").assertDoesNotExist()
        assertEquals(null, c.settingsFlow.value.smartHome.mqtt)
    }

    @Test
    fun anUntrustedCertificateOffersToTrustItsFingerprint() = runComposeUiTest {
        val c =
            controller(SmartHomeUi(webhookUrl = "https://hook.example.org/x")).apply {
                smartHomeTests =
                    listOf(
                        SmartHomeTestOutcome(
                            SmartHomeTarget.WEBHOOK,
                            SmartHomeFailure.CERTIFICATE_UNTRUSTED,
                            "ab12",
                        )
                    )
            }
        show(c)
        onNodeWithTag("smart_home_test_event").performScrollTo().performClick()
        waitForIdle()
        onNodeWithTag("smart_home_fingerprint_webhook")
            .performScrollTo()
            .assertTextContains("ab12", substring = true)
        onNodeWithTag("smart_home_trust_certificate").performScrollTo().performClick()
        assertTrue(c.calls.contains("trustSmartHomeCertificate:WEBHOOK:ab12"))
    }

    @Test
    fun theFailureTimeIsShownInTheDeviceTimeZone() = runComposeUiTest {
        val c = controller(SmartHomeUi(lastFailureWallMs = WALL))
        show(c, TimeZone.getTimeZone("GMT+05:30"))
        // 2026-10-20 02:14 UTC is 07:44 at +05:30.
        onNodeWithTag("smart_home_last_failure")
            .performScrollTo()
            .assertTextContains("7:44", substring = true)
    }

    @Test
    fun noFailureLineWithoutAFailure() = runComposeUiTest {
        show(controller())
        onNodeWithTag("smart_home_last_failure").assertDoesNotExist()
    }
}
