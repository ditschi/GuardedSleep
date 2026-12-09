package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role as SemRole
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Dot
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.rememberLanguageChoices
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.theme.LocalAppColors

/** One saved connection together with the role it belongs to (its rows act on that role). */
internal data class ConnectionRef(val role: Role, val id: ConnectionId)

internal val ROLES_IN_ORDER = listOf(Role.PARENT, Role.BABY)

internal fun Role.tagKey(): String = name.lowercase()

internal fun roleTitleRes(role: Role): Int =
    if (role == Role.PARENT) R.string.native_ui_role_parent_title
    else R.string.native_ui_role_baby_title

@Composable
private fun RoleLabel(role: Role) {
    Text(
        stringResource(roleTitleRes(role)),
        Modifier.testTag("settings_connections_role_${role.tagKey()}").semantics { heading() },
        style = MaterialTheme.typography.titleSmall,
        fontWeight = FontWeight.SemiBold,
        color = LocalAppColors.current.secondaryText,
    )
}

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

/** What a row of the overview shows: title, optional summary and the test tag. */
internal class NavItem(val title: String, val summary: String?, val tag: String)

/** What the overview can open: the set-up check and the page behind a row. */
internal class OverviewNav(val onOpenSetup: () -> Unit, val onPage: (SettingsPage) -> Unit)

/** One row of the overview: title, optional summary, chevron; the whole row is the target. */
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
    ConnectionsCard(app, nav.onPage)
    GroupHeading(
        stringResource(R.string.native_ui_settings_group_this_phone),
        "settings_group_phone",
    )
    AppCard(Modifier.testTag("settings_this_device")) {
        if (app.viewRole == Role.BABY) BabyDeviceRows(nav.onPage)
        else ParentDeviceRows(s, nav.onPage)
        CommonDeviceRows(app, s, nav)
    }
}

@Composable
private fun ConnectionsCard(app: AppState, onPage: (SettingsPage) -> Unit) {
    // The only way to change a connection is to stop first (`device-setup` "Connections read-only
    // while monitoring"): the rows then show no chevron and cannot be opened.
    val readOnly = app.monitoring
    GroupHeading(stringResource(R.string.native_ui_connections_title), "settings_group_connections")
    val anySaved = ROLES_IN_ORDER.any { app.connectionsOf(it).isNotEmpty() }
    AppCard(
        Modifier.testTag("settings_connections"),
        onClick =
            if (!readOnly && anySaved) {
                { onPage(SettingsPage.CONNECTIONS) }
            } else null,
    ) {
        if (anySaved) {
            SavedConnectionLines(app, readOnly)
        } else {
            Body(stringResource(R.string.native_ui_home_empty), tag = "settings_not_paired")
        }
        if (readOnly) {
            ConnectionsReadOnlyNote()
        } else if (anySaved) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                GlyphIcon(Glyph.CHEVRON, LocalAppColors.current.secondaryText)
            }
        }
    }
}

@Composable
private fun SavedConnectionLines(app: AppState, readOnly: Boolean) {
    ROLES_IN_ORDER.forEach { role ->
        val list = app.connectionsOf(role)
        if (list.isNotEmpty()) {
            RoleLabel(role)
            list.forEach { c ->
                ConnectionLine(
                    connectionLabel(c, list, role),
                    "${role.tagKey()}_${c.id}",
                    inUse = readOnly && app.role == role && c.selected,
                )
            }
        }
    }
}

@Composable
private fun BabyDeviceRows(onPage: (SettingsPage) -> Unit) {
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_sound_detection),
            null,
            "settings_nav_detection",
        )
    ) {
        onPage(SettingsPage.DETECTION)
    }
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_silence),
            null,
            "settings_nav_silence",
        )
    ) {
        onPage(SettingsPage.SILENCE)
    }
    NavRow(NavItem(stringResource(R.string.native_ui_talk_baby_title), null, "settings_nav_talk")) {
        onPage(SettingsPage.TALK)
    }
}

@Composable
private fun ParentDeviceRows(s: SettingsState, onPage: (SettingsPage) -> Unit) {
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_alerts),
            alarmToneName(s.connectionAlarmTone),
            "settings_nav_alerts",
        )
    ) {
        onPage(SettingsPage.ALERTS)
    }
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_display),
            themeLabel(s.theme),
            "settings_nav_display",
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
            stringResource(R.string.native_ui_settings_open_at_start_title),
            startModeLabel(app.defaultRole),
            "settings_nav_open_at_start",
        )
    ) {
        nav.onPage(SettingsPage.OPEN_AT_START)
    }
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_check_phone),
            null,
            "settings_open_setup",
        ),
        nav.onOpenSetup,
    )
    val langs = rememberLanguageChoices()
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_language),
            langs.firstOrNull { it.tag == s.language }?.endonym
                ?: stringResource(R.string.native_ui_settings_lang_system),
            "settings_nav_language",
        )
    ) {
        nav.onPage(SettingsPage.LANGUAGE)
    }
    NavRow(
        NavItem(stringResource(R.string.native_ui_settings_group_about), null, "settings_nav_about")
    ) {
        nav.onPage(SettingsPage.ABOUT)
    }
    NavRow(
        NavItem(
            stringResource(R.string.native_ui_settings_group_advanced),
            null,
            "settings_nav_advanced",
        )
    ) {
        nav.onPage(SettingsPage.ADVANCED)
    }
}

/** Why the connections cannot be changed: monitoring is running. */
@Composable
private fun ConnectionsReadOnlyNote() {
    Body(
        stringResource(R.string.native_ui_connections_read_only_note),
        tag = "settings_connections_read_only",
    )
}

/** A saved connection on the overview: its name and "In use". */
@Composable
private fun ConnectionLine(label: String, key: String, inUse: Boolean) {
    Column(Modifier.fillMaxWidth().testTag("settings_connection_row_$key")) {
        Text(
            label,
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurface,
        )
        if (inUse) {
            // Dot and words: the state never rests on colour alone.
            Row(verticalAlignment = Alignment.CenterVertically) {
                Dot(LocalAppColors.current.ok)
                Spacer(Modifier.width(8.dp))
                Body(
                    stringResource(R.string.native_ui_connections_in_use),
                    tag = "settings_connection_in_use",
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }
        }
    }
}

/**
 * Settings › Connections: the saved connections of both roles, grouped under "Parent device" and
 * "Baby device", with rename and forget acting on the row's own role. While monitoring the page is
 * read-only (it is also not reachable from the overview then; this guards a session that starts
 * meanwhile).
 */
@Composable
internal fun ConnectionsPage(
    app: AppState,
    onRename: (ConnectionRef) -> Unit,
    onForget: (ConnectionRef) -> Unit,
) {
    val readOnly = app.monitoring
    ROLES_IN_ORDER.forEach { role ->
        if (app.connectionsOf(role).isNotEmpty()) {
            RoleConnections(role, app, readOnly, ConnectionActions(onRename, onForget))
        }
    }
    if (ROLES_IN_ORDER.none { app.connectionsOf(it).isNotEmpty() }) {
        Body(stringResource(R.string.native_ui_home_empty), tag = "settings_not_paired")
    }
    if (readOnly) {
        ConnectionsReadOnlyNote()
    }
    app.projectServer?.let { ProjectServerSection(it) }
}

/** What a saved connection's row can do: rename or forget it. */
internal class ConnectionActions(
    val onRename: (ConnectionRef) -> Unit,
    val onForget: (ConnectionRef) -> Unit,
)

@Composable
private fun RoleConnections(
    role: Role,
    app: AppState,
    readOnly: Boolean,
    actions: ConnectionActions,
) {
    val list = app.connectionsOf(role)
    val key = role.tagKey()
    Section(roleTitleRes(role), "settings_group_paired_$key") {
        list.forEach { c ->
            Column(
                Modifier.testTag("settings_connection_${key}_${c.id}"),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Body(
                    connectionLabel(c, list, role),
                    tag = "settings_connection_name_${key}_${c.id}",
                    color = MaterialTheme.colorScheme.onSurface,
                )
                if (!readOnly) RenameForgetRow(ConnectionRef(role, c.id), actions)
            }
        }
    }
}

@Composable
private fun RenameForgetRow(ref: ConnectionRef, actions: ConnectionActions) {
    val key = "${ref.role.tagKey()}_${ref.id}"
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_connections_rename),
                "settings_connection_rename_$key",
            ),
            { actions.onRename(ref) },
            modifier = Modifier.weight(1f),
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_forget_confirm),
                "settings_connection_forget_$key",
            ),
            { actions.onForget(ref) },
            modifier = Modifier.weight(1f),
            destructive = true,
        )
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
        // Which role a start without running monitoring opens in; null asks every time.
        listOf(null, Role.BABY, Role.PARENT).forEach { mode ->
            ChoiceRow(
                ControlLabel(
                    startModeLabel(mode),
                    "start_mode_" + (mode?.name?.lowercase() ?: "ask"),
                ),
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
