package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role as SemRole
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.limitName
import org.guardedsleep.app.ui.common.rememberLanguageChoices
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.theme.LocalAppColors

/** A group heading of the overview ("Connections", "This device"). */
@Composable
private fun GroupHeading(text: String, tag: String) {
    Text(
        text,
        Modifier.testTag(tag).semantics { heading() },
        style = MaterialTheme.typography.titleMedium,
        fontWeight = FontWeight.SemiBold,
        color = LocalAppColors.current.secondaryText,
    )
}

/** What a row of the overview shows: symbol, title, optional summary and the test tag. */
internal class NavItem(
    val glyph: Glyph,
    val title: String,
    val summary: String?,
    val tag: String,
)

/** Which symbol a row's tile draws; the drawing itself leaves no trace in the semantics tree. */
internal val SymbolGlyph = SemanticsPropertyKey<Glyph>("SymbolGlyph")

/** The symbol at the start of a row; decorative, the title next to it names the row. */
@Composable
private fun SymbolTile(glyph: Glyph, rowTag: String, modifier: Modifier = Modifier) {
    Box(
        modifier
            .size(36.dp)
            .background(MaterialTheme.colorScheme.surfaceContainerHighest, CircleShape)
            .testTag("${rowTag}_symbol")
            .semantics { this[SymbolGlyph] = glyph },
        contentAlignment = Alignment.Center,
    ) {
        GlyphIcon(glyph, MaterialTheme.colorScheme.primary, size = 20.dp)
    }
}

/** What the overview can open: the set-up check and the page behind a row. */
internal class OverviewNav(
    val onOpenSetup: () -> Unit,
    val onPage: (SettingsPage) -> Unit,
    val onDeviceName: (String) -> Unit,
    /** The system's name for this phone, offered but not stored; null offers nothing. */
    val deviceNameSuggestion: String? = null,
    /** Dev and debug builds only: the Developer row is a main row, not part of About. */
    val hasDeveloper: Boolean = false,
)

/**
 * One row of the overview: symbol, title, optional summary, chevron; the whole row is the target.
 */
@Composable
internal fun NavRow(item: NavItem, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .heightIn(min = 56.dp)
            .clickable(role = SemRole.Button, onClick = onClick)
            .testTag(item.tag),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SymbolTile(item.glyph, item.tag)
        Column(Modifier.weight(1f)) {
            Text(
                item.title,
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurface,
            )
            if (item.summary != null) Body(item.summary)
        }
        GlyphIcon(Glyph.CHEVRON, LocalAppColors.current.secondaryText)
    }
}

/**
 * The overview: the saved connections (read-only while monitoring), then the "This device" rows. A
 * baby device has no alert or display rows: it is always dark and only listens.
 */
@Composable
internal fun SettingsOverview(app: AppState, s: SettingsState, nav: OverviewNav) {
    // The Connection block (`alpha-connection-model`) leads the list; the saved connections
    // themselves live on Home (`manage-saved-connections`).
    app.projectServer?.let { ProjectServerSection(it) }
    GroupHeading(
        stringResource(R.string.native_ui_settings_group_this_phone),
        "settings_group_phone",
    )
    AppCard(Modifier.testTag("settings_this_device")) {
        if (app.viewRole == Role.BABY) BabyDeviceRows(nav.onPage)
        else ParentDeviceRows(s, nav.onPage)
        CommonDeviceRows(app, s, nav)
        // The symbol is added here: the set-up check shows the same field without one.
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            SymbolTile(Glyph.PENCIL, "settings_device_name", Modifier.padding(top = 20.dp))
            Box(Modifier.weight(1f)) {
                DeviceNameRow(
                    DeviceNameUi(s.deviceName, nav.deviceNameSuggestion, nav.onDeviceName),
                    "settings_device_name",
                )
            }
        }
    }
}

/**
 * The name the other device shows for this one when a connection is set up (30 characters). The
 * Settings overview and the setup checklist edit the same setting through it.
 */
@Composable
internal fun DeviceNameRow(ui: DeviceNameUi, tag: String) {
    Column(Modifier.fillMaxWidth().padding(vertical = 8.dp)) {
        OutlinedTextField(
            value = ui.name,
            onValueChange = { ui.onChange(limitName(it)) },
            label = { Text(stringResource(R.string.native_ui_settings_device_name)) },
            singleLine = true,
            modifier = Modifier.fillMaxWidth().testTag(tag),
        )
        Body(stringResource(R.string.native_ui_settings_device_name_help))
        // The system's name for this phone is only offered: nothing is stored until it is tapped.
        // The contract's suggestion is untruncated, so the 30 character limit applies here.
        val offer = ui.suggestion?.let { limitName(it) }
        if (ui.name.isEmpty() && !offer.isNullOrEmpty()) {
            QuietButton(
                ControlLabel(
                    stringResource(R.string.native_ui_settings_device_name_use, offer),
                    "${tag}_use",
                ),
                onClick = { ui.onChange(offer) },
            )
        }
    }
}

@Composable
private fun BabyDeviceRows(onPage: (SettingsPage) -> Unit) {
    NavRow(
        NavItem(
            Glyph.WAVE,
            stringResource(R.string.native_ui_settings_group_sound_detection),
            null,
            "settings_row_detection",
        )
    ) {
        onPage(SettingsPage.DETECTION)
    }
    NavRow(
        NavItem(
            Glyph.ZZ,
            stringResource(R.string.native_ui_settings_group_silence),
            null,
            "settings_row_silence",
        )
    ) {
        onPage(SettingsPage.SILENCE)
    }
    NavRow(
        NavItem(
            Glyph.MIC,
            stringResource(R.string.native_ui_talk_baby_title),
            null,
            "settings_row_talk",
        )
    ) {
        onPage(SettingsPage.TALK)
    }
}

@Composable
private fun ParentDeviceRows(s: SettingsState, onPage: (SettingsPage) -> Unit) {
    NavRow(
        NavItem(
            Glyph.BELL,
            stringResource(R.string.native_ui_settings_group_alerts),
            alarmToneName(s.connectionAlarmTone),
            "settings_row_alerts",
        )
    ) {
        onPage(SettingsPage.ALERTS)
    }
    NavRow(
        NavItem(
            Glyph.MOON,
            stringResource(R.string.native_ui_settings_group_display),
            themeLabel(s.theme),
            "settings_row_display",
        )
    ) {
        onPage(SettingsPage.DISPLAY)
    }
}

/** The rows both roles have: open at start, the set-up check, language, about and advanced. */
@Composable
private fun CommonDeviceRows(app: AppState, s: SettingsState, nav: OverviewNav) {
    NavRow(
        NavItem(
            Glyph.BOLT,
            stringResource(R.string.native_ui_settings_open_at_start_title),
            app.defaultRole?.let { roleTitle(it) },
            "settings_row_open_at_start",
        )
    ) {
        nav.onPage(SettingsPage.OPEN_AT_START)
    }
    NavRow(
        NavItem(
            Glyph.CHECK,
            stringResource(R.string.native_ui_settings_check_phone),
            null,
            "settings_row_check_setup",
        ),
        nav.onOpenSetup,
    )
    val langs = rememberLanguageChoices()
    NavRow(
        NavItem(
            Glyph.GLOBE,
            stringResource(R.string.native_ui_settings_group_language),
            langs.firstOrNull { it.tag == s.language }?.endonym
                ?: stringResource(R.string.native_ui_settings_lang_system),
            "settings_row_language",
        )
    ) {
        nav.onPage(SettingsPage.LANGUAGE)
    }
    NavRow(
        NavItem(
            Glyph.QUESTION,
            stringResource(R.string.native_ui_settings_group_about),
            null,
            "settings_row_about",
        )
    ) {
        nav.onPage(SettingsPage.ABOUT)
    }
    NavRow(
        NavItem(
            Glyph.GEAR,
            stringResource(R.string.native_ui_settings_group_advanced),
            null,
            "settings_row_advanced",
        )
    ) {
        nav.onPage(SettingsPage.ADVANCED)
    }
    if (nav.hasDeveloper) {
        NavRow(
            NavItem(
                Glyph.SHIELD,
                stringResource(R.string.native_ui_settings_developer_title),
                null,
                "settings_row_developer",
            )
        ) {
            nav.onPage(SettingsPage.DEVELOPER)
        }
    }
}

/**
 * Settings › Open at start: the built start mode (which role a start opens in), the parent
 * connection that starts monitoring once per app start, and the baby unit's default connection. All
 * behave as built; only the place moved (`parent-pairing-entry`, `alternate-roles-and-apk-size`).
 */
@Composable
internal fun OpenAtStartPage(controller: AppController, app: AppState) {
    Section(R.string.native_ui_settings_group_start_mode, "settings_group_start_mode") {
        Body(stringResource(R.string.native_ui_settings_open_at_start_mode_hint))
        // Which role a start without running monitoring opens in: only the paired roles, or both
        // when none is paired. There is no "ask every time".
        listOf(Role.BABY, Role.PARENT)
            .filter { app.pairedRoles.isEmpty() || it in app.pairedRoles }
            .forEach { mode ->
                ChoiceRow(
                    ControlLabel(roleTitle(mode), "start_mode_" + mode.name.lowercase()),
                    app.defaultRole == mode,
                ) {
                    controller.setDefaultRole(mode)
                }
            }
    }
    if (app.parentConnections.isNotEmpty()) {
        Section(
            R.string.native_ui_settings_open_at_start_auto_title,
            "settings_group_auto_start",
        ) {
            Body(stringResource(R.string.native_ui_settings_open_at_start_auto_hint))
            // The marked connection starts monitoring at app start; none is allowed.
            ChoiceRow(
                ControlLabel(
                    stringResource(R.string.native_ui_settings_open_at_start_auto_none),
                    "settings_auto_none",
                ),
                app.parentConnections.none { it.isDefault },
            ) {
                controller.clearDefaultConnection(Role.PARENT)
            }
            app.parentConnections.forEach { c ->
                ChoiceRow(
                    ControlLabel(
                        connectionLabel(c, app.parentConnections, Role.PARENT),
                        "settings_connection_default_${c.id}",
                    ),
                    c.isDefault,
                ) {
                    controller.setDefaultConnection(Role.PARENT, c.id)
                }
            }
        }
    }
    if (app.babyConnections.isNotEmpty()) {
        Section(
            R.string.native_ui_settings_open_at_start_default_title,
            "settings_group_baby_default",
        ) {
            app.babyConnections.forEach { c ->
                ChoiceRow(
                    ControlLabel(
                        connectionLabel(c, app.babyConnections, Role.BABY),
                        "settings_baby_default_${c.id}",
                    ),
                    c.isDefault,
                ) {
                    controller.setDefaultConnection(Role.BABY, c.id)
                }
            }
        }
    }
}
