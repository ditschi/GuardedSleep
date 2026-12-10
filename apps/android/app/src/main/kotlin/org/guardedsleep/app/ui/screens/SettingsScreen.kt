package org.guardedsleep.app.ui.screens

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.SettingsState

internal val HoldOptions = listOf(3, 5, 10, 15)

/**
 * Build identity shown in Settings. Passed in from the wiring (Entry.kt) so screenshots and tests
 * use a fixed value instead of the commit of the build under test.
 */
data class BuildInfo(val version: String, val commit: String, val commitTime: String) {
    companion object {
        val Preview = BuildInfo("0.1.0-alpha.1", "0123abcd", "2026-01-01 12:00 UTC")
    }
}

/** The pages of Settings: the list and one page per row (`device-setup` "Settings structure"). */
enum class SettingsPage(@StringRes val titleRes: Int) {
    ROOT(R.string.native_ui_common_settings),
    ALERTS(R.string.native_ui_settings_group_alerts),
    DETECTION(R.string.native_ui_settings_group_sound_detection),
    SILENCE(R.string.native_ui_settings_group_silence),
    TALK(R.string.native_ui_talk_baby_title),
    DISPLAY(R.string.native_ui_settings_group_display),
    OPEN_AT_START(R.string.native_ui_settings_open_at_start_title),
    LANGUAGE(R.string.native_ui_settings_group_language),
    ABOUT(R.string.native_ui_settings_group_about),
    ADVANCED(R.string.native_ui_settings_group_advanced),
    DEVELOPER(R.string.native_ui_settings_developer_title),
}

/** What the host decides: leave Settings, open the set-up check, run a test alert. */
class SettingsCallbacks(
    val onBack: () -> Unit,
    val onOpenSetup: () -> Unit,
    val onTestAlert: () -> Unit,
)

/** The dialogs of Settings. */
@Stable
private class SettingsDialogs {
    var confirmAdvanced by mutableStateOf(false)
}

private class SettingsEnv(
    val controller: AppController,
    val callbacks: SettingsCallbacks,
    val buildInfo: BuildInfo,
    val dialogs: SettingsDialogs,
    val goTo: (SettingsPage) -> Unit,
)

/**
 * S12: the flat Settings list (the Connection block, then the rows of the device) with one page
 * behind each row and none behind a page. Advanced opens behind one warning that is not stored.
 * [initialPage] and [onPageChange] let the caller keep the page across the set-up check; back on a
 * page returns to the list, back on the list calls the callbacks' `onBack`.
 */
@Composable
fun SettingsScreen(
    controller: AppController,
    callbacks: SettingsCallbacks,
    buildInfo: BuildInfo = BuildInfo.Preview,
    initialPage: SettingsPage = SettingsPage.ROOT,
    entryPage: SettingsPage = SettingsPage.ROOT,
    onPageChange: (SettingsPage) -> Unit = {},
) {
    var page by rememberSaveable { mutableStateOf(initialPage) }
    val goTo = { p: SettingsPage ->
        page = p
        onPageChange(p)
    }
    val dialogs = remember { SettingsDialogs() }
    // A page goes back to the overview, the overview back to where Settings was opened from.
    // A page a link opened Settings on goes back to where the link was, not to the overview.
    val goBack = {
        if (page == SettingsPage.ROOT || page == entryPage) callbacks.onBack()
        else goTo(SettingsPage.ROOT)
    }
    BackHandler(onBack = goBack)
    ScreenRoot("settings") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            SettingsHeader(page, goBack)
            SettingsPageContent(page, SettingsEnv(controller, callbacks, buildInfo, dialogs, goTo))
        }
        SettingsDialogHost(dialogs) { goTo(SettingsPage.ADVANCED) }
    }
}

@Composable
private fun SettingsHeader(page: SettingsPage, onBack: () -> Unit) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        GlyphButton(
            GlyphLabel(Glyph.BACK, stringResource(R.string.native_ui_common_back), "settings_back"),
            onBack,
        )
        Text(
            stringResource(page.titleRes),
            Modifier.testTag("settings_title").semantics { heading() },
            style = MaterialTheme.typography.headlineMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onBackground,
        )
    }
}

/** The pages that read the saved connections or the build; the rest are [DevicePage]s. */
@Composable
private fun SettingsPageContent(page: SettingsPage, env: SettingsEnv) {
    val controller = env.controller
    val app = controller.app.collectAsState().value
    val s = controller.settings.collectAsState().value
    when (page) {
        SettingsPage.ROOT ->
            SettingsOverview(
                app,
                s,
                OverviewNav(
                    env.callbacks.onOpenSetup,
                    { p ->
                        if (p == SettingsPage.ADVANCED) env.dialogs.confirmAdvanced = true
                        else env.goTo(p)
                    },
                    { name -> env.controller.updateSettings { it.copy(deviceName = name) } },
                    deviceNameSuggestion = controller.systemDeviceNameSuggestion,
                    hasDeveloper = controller.devSettings != null,
                ),
            )
        SettingsPage.OPEN_AT_START -> OpenAtStartPage(controller, app)
        SettingsPage.ALERTS ->
            AlertsPage(
                controller,
                s,
                env.callbacks.onTestAlert,
            )
        SettingsPage.ABOUT -> AboutPage(env.buildInfo)
        // Renders nothing in alpha and release builds (D26); the row is hidden there as well.
        SettingsPage.DEVELOPER -> DevSettingsSection(controller.devSettings)
        else -> DevicePage(page, env, s)
    }
}

@Composable
private fun DevicePage(page: SettingsPage, env: SettingsEnv, s: SettingsState) {
    val controller = env.controller
    val b = controller.baby.collectAsState().value
    when (page) {
        SettingsPage.DETECTION -> DetectionPage(controller, s, b)
        SettingsPage.SILENCE -> SilencePage(controller, s, b)
        SettingsPage.TALK -> TalkPage(controller, s)
        SettingsPage.DISPLAY -> DisplayPage(controller, s)
        SettingsPage.LANGUAGE -> LanguagePage(controller, s)
        SettingsPage.ADVANCED -> AdvancedPage(controller, s)
        else -> Unit
    }
}

@Composable
private fun SettingsDialogHost(dialogs: SettingsDialogs, onOpenAdvanced: () -> Unit) {
    if (dialogs.confirmAdvanced) {
        AdvancedWarningDialog(
            onConfirm = {
                dialogs.confirmAdvanced = false
                onOpenAdvanced()
            },
            onDismiss = { dialogs.confirmAdvanced = false },
        )
    }
}
