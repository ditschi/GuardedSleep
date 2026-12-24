@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.runAndroidComposeUiTest
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState
import org.guardedsleep.app.ui.model.ProjectServerUi
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewState
import org.guardedsleep.app.ui.model.SettingsState
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * `simplify-navigation` slice 3 (`device-setup`): Settings is one flat list, each row opens one
 * page that opens no further page, Advanced opens behind one warning, the signaling servers are
 * rows with a Default chip and a confirmed delete, and the Developer row exists only in dev builds.
 * Rows and controls are selected by the ids of the design ("Test ids").
 */
class FlatSettingsTests : ShotBase() {
    private val projectUrl = "wss://gs.mydata.rocks/signaling"
    private val ownUrl = "wss://own.example/signal"
    private val operator =
        ProjectServerUi("Example Operator", "DE", "https://p.example", "https://i.example")
    private val parentRows =
        listOf(
            "alerts",
            "display",
            "open_at_start",
            "check_setup",
            "language",
            "about",
            "advanced",
        )
    private val babyRows =
        listOf(
            "detection",
            "silence",
            "talk",
            "open_at_start",
            "check_setup",
            "language",
            "about",
            "advanced",
        )

    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.openSettings(
        c: FakeAppController
    ): FakeAppController {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        waitForIdle()
        onNodeWithTag("settings_gear").performClick()
        return c
    }

    private fun AndroidComposeUiTest<ComponentActivity>.assertRowCount(prefix: String, n: Int) =
        onAllNodes(
                SemanticsMatcher("test tag starts with $prefix") {
                    it.config.getOrNull(SemanticsProperties.TestTag)?.startsWith(prefix) == true
                }
            )
            .assertCountEquals(n)

    private fun AndroidComposeUiTest<ComponentActivity>.assertRows(
        shown: List<String>,
        absent: List<String>,
    ) {
        shown.forEach { onNodeWithTag("settings_row_$it").performScrollTo().assertIsDisplayed() }
        absent.forEach { onNodeWithTag("settings_row_$it").assertDoesNotExist() }
    }

    private val parentApp = twoConnectionsApp.copy(projectServer = operator)

    // spec: device-setup/rows-depend-on-the-role
    @Test
    fun aParentSeesItsRowsAndNoSoundRows() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp))
            assertRows(shown = parentRows, absent = listOf("detection", "silence", "talk"))
            onNodeWithTag("settings_device_name").performScrollTo().assertIsDisplayed()
        }

    // spec: device-setup/rows-depend-on-the-role
    @Test
    fun aBabyDeviceSeesItsRowsAndNoDisplayRow() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = BabyApp.copy(permissionsIntroDone = true)))
            assertRows(shown = babyRows, absent = listOf("display", "alerts"))
            onNodeWithTag("settings_device_name").performScrollTo().assertIsDisplayed()
        }

    // spec: device-setup/depth-limit
    @Test
    fun everyRowOpensOnePageThatOpensNoFurtherPage() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp, settings = SettingsState()))
            listOf("alerts", "display", "open_at_start", "language", "about").forEach { row ->
                onNodeWithTag("settings_row_$row").performScrollTo().performClick()
                onNodeWithTag("settings_title").assertIsDisplayed()
                assertRowCount("settings_row_", 0)
                // No page of a page: the old nested links and the tone picker are gone.
                assertRowCount("settings_nav_", 0)
                onNodeWithTag("settings_alarm_tone").assertDoesNotExist()
                back()
                onNodeWithTag("settings_group_phone").assertIsDisplayed()
            }
        }

    // spec: device-setup/finding-the-alarm-tone
    // spec: device-setup/alarm-tone-picker-returns-to-settings
    @Test
    fun theAlarmToneIsAnInlineListOnTheAlertsPage() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = FakeAppController(app = parentApp)
            openSettings(c)
            onNodeWithTag("settings_row_alerts").performScrollTo().performClick()

            onNodeWithTag("settings_alarm_tone").assertDoesNotExist()
            onNodeWithTag("alarm_tone_low").performScrollTo().assertIsDisplayed()
            onNodeWithTag("alarm_tone_low").performClick()
            assertEquals(AlarmToneId("low"), c.settingsFlow.value.connectionAlarmTone)
            back()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
        }

    // spec: device-setup/opening-advanced
    @Test
    fun advancedAsksOnceThenShowsThePageWithoutTheSwitch() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp))
            onNodeWithTag("settings_row_advanced").performScrollTo().performClick()

            onNodeWithTag("advanced_warning_continue").assertIsDisplayed()
            onNodeWithTag("settings_advanced_toggle").assertDoesNotExist()
            onNodeWithTag("advanced_warning_continue").performClick()

            onNodeWithTag("settings_group_advanced").assertIsDisplayed()
            onNodeWithTag("settings_advanced_toggle").assertDoesNotExist()
            onNodeWithTag("settings_only_local").performScrollTo().assertIsDisplayed()
        }

    // spec: device-setup/cancelling-the-warning
    @Test
    fun cancellingTheWarningStaysOnTheList() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp))
            onNodeWithTag("settings_row_advanced").performScrollTo().performClick()
            onNodeWithTag("advanced_warning_cancel").performClick()

            onNodeWithTag("settings_group_phone").assertIsDisplayed()
            onNodeWithTag("settings_group_advanced").assertDoesNotExist()
        }

    // spec: device-setup/opening-advanced
    @Test
    fun theUnlockIsNotStoredSoTheNextEntryWarnsAgain() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = FakeAppController(app = parentApp)
            openSettings(c)
            onNodeWithTag("settings_row_advanced").performScrollTo().performClick()
            onNodeWithTag("advanced_warning_continue").performClick()
            // The dialog window is gone one frame after the click; back must see the page behind
            // it.
            onNodeWithTag("settings_url_new").assertExists()
            back()
            onNodeWithTag("settings_row_advanced").performScrollTo().performClick()

            onNodeWithTag("advanced_warning_continue").assertIsDisplayed()
            assertEquals(false, c.settingsFlow.value.advancedEnabled)
        }

    private fun advancedWithServers() =
        FakeAppController(
            app = parentApp,
            settings =
                SettingsState(
                    signalingUrls = listOf(projectUrl, ownUrl),
                    projectHost = "gs.mydata.rocks",
                ),
        )

    private fun AndroidComposeUiTest<ComponentActivity>.openAdvanced(c: FakeAppController) {
        openSettings(c)
        onNodeWithTag("settings_row_advanced").performScrollTo().performClick()
        onNodeWithTag("advanced_warning_continue").performClick()
    }

    // spec: device-setup/project-server-row-cannot-be-removed
    @Test
    fun theProjectServerRowHasTheDefaultChipAndNoTrashButAHint() =
        runAndroidComposeUiTest<ComponentActivity> {
            openAdvanced(advancedWithServers())

            onNodeWithTag("signaling_row_0").performScrollTo().assertIsDisplayed()
            onNodeWithTag("signaling_default_chip").performScrollTo().assertIsDisplayed()
            onNodeWithTag("signaling_project_hint").performScrollTo().assertIsDisplayed()
            onNodeWithTag("signaling_project_host").performScrollTo().assertIsDisplayed()
            onNodeWithTag("signaling_delete_0").assertDoesNotExist()
            onNodeWithTag("signaling_row_1").performScrollTo().assertIsDisplayed()
            onNodeWithTag("signaling_delete_1").performScrollTo().assertIsDisplayed()
        }

    // spec: device-setup/removing-a-server
    @Test
    fun removingAServerAsksFirstAndKeepKeepsIt() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = advancedWithServers()
            openAdvanced(c)
            onNodeWithTag("signaling_delete_1").performScrollTo().performClick()
            onNodeWithTag("dialog_signaling_remove").assertIsDisplayed()
            onNodeWithTag("dialog_signaling_remove_cancel").performClick()
            assertEquals(listOf(projectUrl, ownUrl), c.settingsFlow.value.signalingUrls)

            onNodeWithTag("signaling_delete_1").performScrollTo().performClick()
            onNodeWithTag("dialog_signaling_remove_confirm").performClick()
            assertEquals(listOf(projectUrl), c.settingsFlow.value.signalingUrls)
            onNodeWithTag("signaling_row_0").assertIsDisplayed()
            onNodeWithTag("signaling_row_1").assertDoesNotExist()
        }

    // spec: device-setup/removing-a-server
    @Test
    fun anInvalidServerAddressIsStillRejected() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = advancedWithServers()
            openAdvanced(c)
            onNodeWithTag("settings_url_new")
                .performScrollTo()
                .performTextInput("http://not-a-websocket")
            onNodeWithTag("settings_url_add").performScrollTo().performClick()
            assertEquals(listOf(projectUrl, ownUrl), c.settingsFlow.value.signalingUrls)
        }

    // spec: device-setup/connection-block-on-top
    @Test
    fun theConnectionBlockOnTopNamesTheProjectServerAndPointsToTheSwitch() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp))
            onNodeWithTag("settings_connection_block").assertIsDisplayed()
            onNodeWithTag("settings_project_who").assertIsDisplayed()
            onNodeWithTag("settings_connection_switch_hint").assertIsDisplayed()
        }

    @Test
    fun aboutOpensTheSourceCodeRepository() =
        runAndroidComposeUiTest<ComponentActivity> {
            val opened = mutableListOf<String>()
            val uri =
                object : UriHandler {
                    override fun openUri(uri: String) {
                        opened += uri
                    }
                }
            setContent {
                CompositionLocalProvider(
                    LocalUiEnv provides TestEnv,
                    LocalUriHandler provides uri,
                ) {
                    GuardedSleepRoot(FakeAppController(app = parentApp))
                }
            }
            waitForIdle()
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_row_about").performScrollTo().performClick()
            onNodeWithTag("settings_source_link").performScrollTo().performClick()
            assertEquals(listOf("https://github.com/ditschi/GuardedSleep"), opened)
        }

    // spec: device-setup/release-build
    @Test
    fun aReleaseBuildHasNoDeveloperRow() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp, devSettings = null))
            onNodeWithTag("settings_row_advanced").performScrollTo().assertIsDisplayed()
            onNodeWithTag("settings_row_developer").assertDoesNotExist()
        }

    // spec: device-setup/dev-build
    @Test
    fun aDevBuildShowsDeveloperAsAMainRowAndNotUnderAbout() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = parentApp, devSettings = FakeDevSettings()))
            onNodeWithTag("settings_row_developer").performScrollTo().assertIsDisplayed()

            onNodeWithTag("settings_row_about").performScrollTo().performClick()
            onNodeWithTag("settings_group_developer").assertDoesNotExist()
        }
}

private class FakeDevSettings : DevSettings {
    override val state: StateFlow<DevSettingsState> = MutableStateFlow(DevSettingsState())

    override fun setClassify(on: Boolean) = Unit

    override fun setKeepAudio(on: Boolean) = Unit

    override fun setKeepAwake(on: Boolean) = Unit

    override fun export() = Unit

    override fun deleteAll() = Unit

    override val review: StateFlow<ReviewState> = MutableStateFlow(ReviewState())

    override fun reviewOpen() = Unit

    override fun reviewClose() = Unit

    override fun play(base: String) = Unit

    override fun stopPlayback() = Unit

    override fun label(base: String, label: ReviewLabel) = Unit
}
