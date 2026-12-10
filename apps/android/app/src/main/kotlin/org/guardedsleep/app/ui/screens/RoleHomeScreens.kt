package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.BabyPermissionCards
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.RenameDialog
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.rememberMicrophoneGranted
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.connectionCap
import org.guardedsleep.app.ui.theme.LocalAppColors

/**
 * S01: the first start only, with no pairing in either role. Two large choices (120 dp each) and
 * the settings gear; the start mode is not set here but in Settings › Open at start.
 */
@Composable
fun RoleScreen(controller: AppController, onSettings: () -> Unit = {}) {
    val settingsLabel = stringResource(R.string.native_ui_common_settings)
    ScreenRoot("role") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            // The gear is the only way to the own relay, TURN and the only-local switch before
            // the first pairing (`device-setup` "Role choice").
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Title(
                    stringResource(R.string.native_ui_role_title),
                    "role_title",
                    Modifier.weight(1f),
                )
                GlyphButton(GlyphLabel(Glyph.GEAR, settingsLabel, "settings_gear"), onSettings)
            }
            RoleCard(
                RoleCardSpec(
                    "role_baby",
                    Glyph.MIC,
                    R.string.native_ui_role_baby_title,
                    R.string.native_ui_role_baby_hint,
                )
            ) {
                controller.chooseRole(Role.BABY)
            }
            RoleCard(
                RoleCardSpec(
                    "role_parent",
                    Glyph.BELL,
                    R.string.native_ui_role_parent_title,
                    R.string.native_ui_role_parent_hint,
                )
            ) {
                controller.chooseRole(Role.PARENT)
            }
            Body(stringResource(R.string.native_ui_role_order_hint), tag = "role_order_hint")
            PrivacyLine("role_privacy_note")
        }
    }
}

/** The privacy promise: encrypted between the devices, no account, no cloud recording. */
@Composable
internal fun PrivacyLine(tag: String) {
    Row(
        Modifier.fillMaxWidth().testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        GlyphIcon(Glyph.SHIELD, LocalAppColors.current.secondaryText, size = 20.dp)
        Body(stringResource(R.string.native_ui_home_privacy))
    }
}

/** What a role card shows: the test tag, the glyph, the title and the hint. */
private class RoleCardSpec(
    val tag: String,
    val glyph: Glyph,
    @StringRes val title: Int,
    @StringRes val hint: Int,
)

@Composable
private fun RoleCard(spec: RoleCardSpec, onClick: () -> Unit) {
    AppCard(Modifier.testTag(spec.tag).heightIn(min = 120.dp), onClick = onClick) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 88.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(spec.glyph, MaterialTheme.colorScheme.primary, size = 40.dp)
            Column(Modifier.weight(1f)) {
                Text(
                    stringResource(spec.title),
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Body(stringResource(spec.hint), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

private fun AppState.entersParentScan(autoScanned: Boolean) =
    role == Role.PARENT && parentConnections.isEmpty() && !autoScanned

/**
 * S06: one Home with both roles (`device-setup` "Role choice"). Each role has its saved connections
 * with one Start each, and its own "Set up new devices". Start picks the role and the pairing. With
 * two paired roles a star on each header marks the default role; with one, that role is the default
 * and the other is a single line. The start mode and the automatic start live in Settings › Open at
 * start, reached from the gear.
 */
@Composable
fun HomeScreen(
    controller: AppController,
    onSettings: () -> Unit,
    /** True once the parent's empty home opened the scan screen for this entry. */
    autoScanned: Boolean = true,
    onAutoScanned: () -> Unit = {},
) {
    val app = controller.app.collectAsState().value
    val settings = controller.settings.collectAsState().value
    // `device-setup`, "Parent pairing entry": with no parent pairing saved, the parent role goes
    // straight to the scan screen, once. Cancelling lands here again; the flag keeps it from
    // reopening.
    LaunchedEffect(app.role, app.parentConnections.isEmpty(), autoScanned) {
        if (app.entersParentScan(autoScanned)) {
            onAutoScanned()
            controller.startPairing()
        }
    }
    val settingsLabel = stringResource(R.string.native_ui_common_settings)
    val dialogs = remember { RowDialogs() }
    ScreenRoot("home") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Title(
                    stringResource(R.string.native_ui_common_app_name),
                    "home_title",
                    Modifier.weight(1f),
                )
                // The gear sits in the header; the whole 48 dp square is the target.
                GlyphButton(GlyphLabel(Glyph.GEAR, settingsLabel, "settings_gear"), onSettings)
            }
            // With one paired role only that role shows, and the other is one line; with none
            // paired (or both) both sections show.
            val shown = app.pairedRoles.ifEmpty { Role.entries.toSet() }
            val stars = app.pairedRoles.isNotEmpty()
            if (Role.PARENT in shown) {
                HomeRole(
                    controller,
                    HomeRoleSpec(
                        Role.PARENT,
                        app.parentConnections,
                        cap = app.connectionCap(Role.PARENT),
                        riskyDefault = controller.alertSettingRisky(settings.defaultAlertSetting),
                        starred = stars,
                        isDefault = app.defaultRole == Role.PARENT,
                    ),
                    dialogs,
                )
            }
            if (Role.BABY in shown) {
                HomeRole(
                    controller,
                    HomeRoleSpec(
                        Role.BABY,
                        app.babyConnections,
                        cap = app.connectionCap(Role.BABY),
                        micNeeded = app.microphoneNeeded,
                        starred = stars,
                        isDefault = app.defaultRole == Role.BABY,
                    ),
                    dialogs,
                )
            }
            Role.entries.filter { it !in shown }.forEach { OtherRoleLine(controller, it) }
            PrivacyLine("home_privacy")
        }
        // The sheet first: the forget confirmation it opens must be drawn above it.
        CapSheetHost(controller, dialogs)
        HomeDialogs(controller, dialogs)
    }
}

/** What a role's section shows: its role and connections and which extras apply. */
private class HomeRoleSpec(
    val role: Role,
    val connections: List<ConnectionUi>,
    /** How many connections the role keeps (`AppState.connectionCap`). */
    val cap: Int,
    /** The stored default alert setting has no sound (`rework-noise-alerting` Home line). */
    val riskyDefault: Boolean = false,
    /** The baby unit has no microphone permission: show the warning, not the start rows. */
    val micNeeded: Boolean = false,
    /** The header carries the default-role star. */
    val starred: Boolean = false,
    /** This role is the default one (the star is filled). */
    val isDefault: Boolean = false,
)

/** A role as a section header, its connections on one card, then its "Set up new devices". */
@Composable
private fun HomeRole(controller: AppController, spec: HomeRoleSpec, dialogs: RowDialogs) {
    val role = spec.role
    val key = role.name.lowercase()
    val isParent = role == Role.PARENT
    RoleHeader(controller, spec, key, dialogs)
    // The baby unit's permission cards before it starts: the microphone one blocks the start rows.
    val micBlocked = !isParent && spec.micNeeded && !rememberMicrophoneGranted()
    if (!isParent) BabyPermissionCards(tag = "home_baby_gate")
    RoleConnections(controller, spec, micBlocked, dialogs)
    if (spec.riskyDefault && spec.connections.isNotEmpty()) {
        Body(
            stringResource(R.string.native_ui_alert_setting_risky_title),
            tag = "home_alert_risky",
            color = LocalAppColors.current.warn,
        )
    }
    val full = spec.connections.size >= spec.cap
    if (full) {
        Body(
            stringResource(R.string.native_ui_connections_cap_line, spec.cap),
            tag = "home_cap_line_$key",
        )
    }
    // Never hidden for being full: at the cap it explains instead of pairing.
    SecondaryButton(
        ControlLabel(
            stringResource(
                if (isParent) R.string.native_ui_connections_new_baby
                else R.string.native_ui_connections_new_parent
            ),
            "home_new_pairing_$key",
        ),
        { if (full) dialogs.capSheet = role else controller.setUpNewDevices(role) },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun RoleHeader(
    controller: AppController,
    spec: HomeRoleSpec,
    key: String,
    dialogs: RowDialogs,
) {
    val role = spec.role
    val isParent = role == Role.PARENT
    val focus = remember { FocusRequester() }
    // After a forget the focus lands here: the row it was on is gone.
    LaunchedEffect(dialogs.focusHeaderOf) {
        if (dialogs.focusHeaderOf == role) {
            dialogs.focusHeaderOf = null
            focus.requestFocus()
        }
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                stringResource(
                    if (isParent) R.string.native_ui_role_parent_title
                    else R.string.native_ui_role_baby_title
                ),
                Modifier.focusRequester(focus)
                    .focusable()
                    .testTag("home_role_header_$key")
                    .semantics {
                        heading()
                    },
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onBackground,
            )
            Body(
                stringResource(
                    if (isParent) R.string.native_ui_role_parent_hint
                    else R.string.native_ui_role_baby_hint
                )
            )
        }
        if (spec.starred) DefaultStar(controller, spec, key)
    }
}

/** The star of a role header: filled when the role opens first, an outline button to make it so. */
@Composable
private fun DefaultStar(controller: AppController, spec: HomeRoleSpec, key: String) {
    val title =
        stringResource(
            if (spec.role == Role.PARENT) R.string.native_ui_role_parent_title
            else R.string.native_ui_role_baby_title
        )
    val description =
        if (spec.isDefault) stringResource(R.string.native_ui_role_default_on)
        else stringResource(R.string.native_ui_role_default_off, title)
    GlyphButton(
        GlyphLabel(
            if (spec.isDefault) Glyph.STAR else Glyph.STAR_OUTLINE,
            description,
            "role_default_star_$key",
        ),
        { if (!spec.isDefault) controller.setDefaultRole(spec.role) },
    )
}

/** The unpaired role as one line: tapping it sets that role up on this device. */
@Composable
private fun OtherRoleLine(controller: AppController, role: Role) {
    QuietButton(
        ControlLabel(
            stringResource(
                if (role == Role.PARENT) R.string.native_ui_home_other_role_parent
                else R.string.native_ui_home_other_role_baby
            ),
            "role_other_line",
        ),
        { controller.setUpNewDevices(role) },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun RoleConnections(
    controller: AppController,
    spec: HomeRoleSpec,
    micBlocked: Boolean,
    dialogs: RowDialogs,
) {
    val role = spec.role
    val key = role.tagKey()
    val connections = spec.connections
    val today = controller.app.collectAsState().value.todayEpochDay
    if (connections.isEmpty()) {
        Body(stringResource(R.string.native_ui_home_empty), tag = "home_empty_$key")
    } else if (!micBlocked) {
        AppCard(Modifier.testTag("home_connections_$key")) {
            connections.forEach { c ->
                ConnectionRow(
                    ConnectionRowSpec(role, c, connectionLabel(c, connections, role), today),
                    ConnectionRowActions(
                        dialogs,
                        onStart = { controller.startConnection(role, c.id) },
                        onAutoConnect = { on ->
                            if (on) controller.setDefaultConnection(role, c.id)
                            else controller.clearDefaultConnection(role)
                        },
                    ),
                )
            }
        }
        LostDeviceEnd(key, dialogs)
    }
}

/** The end of the list: how to cut off a lost device, and "Forget all connections". */
@Composable
private fun LostDeviceEnd(key: String, dialogs: RowDialogs) {
    Body(
        stringResource(R.string.native_ui_connections_lost_device_hint),
        tag = "home_lost_device_hint_$key",
    )
    QuietButton(
        ControlLabel(stringResource(R.string.native_ui_forget_all_action), "home_forget_all_$key"),
        { dialogs.forgettingAll = true },
        modifier = Modifier.fillMaxWidth(),
    )
}

/** The dialogs of Home: rename and forget act on the connection's own role. */
@Composable
private fun HomeDialogs(controller: AppController, dialogs: RowDialogs) {
    val app = controller.app.collectAsState().value
    val view = LocalView.current
    dialogs.renaming?.let { ref ->
        val list = app.connectionsOf(ref.role)
        val c = list.firstOrNull { it.id == ref.id }
        RenameDialog(
            initial = c?.let { connectionLabel(it, list, ref.role) }.orEmpty(),
            onSave = { controller.renameConnection(ref.role, ref.id, it) },
            onDismiss = {
                dialogs.renaming = null
                dialogs.focusPencilOf = ref
            },
        )
    }
    if (dialogs.forgettingAll) {
        ForgetAllDialog(
            babies = app.parentConnections.size,
            parents = app.babyConnections.size,
            // True only when no record and no key is left; false keeps the dialog open to retry.
            onConfirm = { controller.forgetAll().also { if (it) dialogs.forgettingAll = false } },
            onDismiss = { dialogs.forgettingAll = false },
        )
    }
    dialogs.forgetting?.let { ref ->
        val list = app.connectionsOf(ref.role)
        val c = list.firstOrNull { it.id == ref.id }
        // Bound to the local id: a connection that is gone (or whose slot was reused) closes it.
        if (c == null) {
            LaunchedEffect(ref) { dialogs.forgetting = null }
            return@let
        }
        val label = connectionLabel(c, list, ref.role)
        val forgotten = stringResource(R.string.native_ui_connections_forgotten, label)
        ForgetConnectionDialog(
            spec = ForgetSpec(label, ref.role, c.isDefault),
            onConfirm = {
                dialogs.forgetting = null
                // The controller re-checks: in use or no longer saved, nothing is deleted.
                controller.forgetConnection(ref.role, ref.id)
                dialogs.focusHeaderOf = ref.role
                // TalkBack hears "forgotten" only when the connection has really left the list; a
                // refusal (in use, already gone) stays silent. The controller updates the contract
                // before it returns, so the list read here is the settled one.
                // View.announceForAccessibility is kept: a Compose live region needs a node that
                // is on screen, and the forgotten row is not, so there is no equivalent that is
                // known to speak the same way under TalkBack.
                if (controller.app.value.connectionsOf(ref.role).none { it.id == ref.id }) {
                    view.announceForAccessibility(forgotten)
                }
            },
            onDismiss = { dialogs.forgetting = null },
        )
    }
}
