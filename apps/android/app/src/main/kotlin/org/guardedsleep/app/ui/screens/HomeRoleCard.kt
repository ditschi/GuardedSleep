@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import android.Manifest
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.Role as SemanticsRole
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.BabyPermissionCards
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.rememberMicrophoneGranted
import org.guardedsleep.app.ui.common.rememberPermissionRequest
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.theme.LocalAppColors

/** What a role's card shows: its role and connections and which extras apply. */
internal class HomeRoleSpec(
    val role: Role,
    val connections: List<ConnectionUi>,
    /** How many connections the role keeps (`AppState.connectionCap`). */
    val cap: Int,
    /** The stored default alert setting has no sound (`rework-noise-alerting` Home line). */
    val riskyDefault: Boolean = false,
    /** The baby unit has no microphone permission: show the warning, not the start rows. */
    val micNeeded: Boolean = false,
    /** The header carries the favourite star (both roles are paired). */
    val starred: Boolean = false,
    /** This role is the favourite one (the star is filled). */
    val isDefault: Boolean = false,
)

/**
 * One role of this device as a card (`device-setup` "Role cards"): header with the favourite star,
 * the role's hint, the list of paired devices of the other role and the add button. An unpaired
 * role is the same card with the add button only.
 */
@Composable
internal fun HomeRoleCard(controller: AppController, spec: HomeRoleSpec, dialogs: RowDialogs) {
    val key = spec.role.tagKey()
    val hasRows = spec.connections.isNotEmpty()
    val full = spec.connections.size >= spec.cap
    AppCard(
        Modifier.testTag("home_role_card_$key").semantics { isTraversalGroup = true },
        container = MaterialTheme.colorScheme.surfaceContainer,
    ) {
        RoleCardHeader(controller, spec, dialogs)
        if (spec.role == Role.BABY && hasRows) BabyStartButton(controller, spec.connections)
        RoleCardRows(controller, spec, dialogs)
        // Read before the button: at the cap it explains why the button opens a sheet.
        if (full) CapLine(spec.cap, key)
        AddConnectionButton(
            addLabel(spec.role, hasRows, "home_new_pairing_$key"),
            { if (full) dialogs.capSheet = spec.role else controller.setUpNewDevices(spec.role) },
        )
    }
}

/** The card's middle: the baby unit's permission cards, the list and the risky-default line. */
@Composable
private fun RoleCardRows(controller: AppController, spec: HomeRoleSpec, dialogs: RowDialogs) {
    val isBaby = spec.role == Role.BABY
    // The baby unit's permission cards before it starts: the microphone one blocks the start rows.
    val micBlocked = isBaby && spec.micNeeded && !rememberMicrophoneGranted()
    val hasRows = spec.connections.isNotEmpty()
    if (isBaby) BabyPermissionCards(tag = "home_baby_gate")
    if (hasRows && !micBlocked) RoleList(controller, spec, dialogs)
    if (hasRows && spec.riskyDefault) RiskyDefaultLine()
}

/**
 * "Start as baby device" (`device-setup` "Start button on the baby role card"): what a tap on the
 * row of the last used parent device does. Without the microphone it asks for it instead. The
 * permission is read here: the state's `microphoneNeeded` speaks for the current role only.
 */
@Composable
private fun BabyStartButton(controller: AppController, connections: List<ConnectionUi>) {
    val granted = rememberMicrophoneGranted()
    val askForMicrophone = rememberPermissionRequest(Manifest.permission.RECORD_AUDIO)
    Button(
        onClick = {
            if (granted) controller.startConnection(Role.BABY, lastUsed(connections).id)
            else askForMicrophone()
        },
        modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp).testTag("home_baby_start"),
    ) {
        Text(
            stringResource(
                if (granted) R.string.native_ui_home_start_baby
                else R.string.native_ui_talk_perm_allow
            )
        )
    }
}

/** The last session is kept by day only, so among equals the selected row wins. */
private fun lastUsed(connections: List<ConnectionUi>): ConnectionUi =
    connections.maxWith(
        compareBy<ConnectionUi> { it.lastUsedDay ?: Int.MIN_VALUE }.thenBy { it.selected }
    )

@Composable
private fun RiskyDefaultLine() {
    Body(
        stringResource(R.string.native_ui_alert_setting_risky_title),
        tag = "home_alert_risky",
        color = LocalAppColors.current.warn,
    )
}

@Composable
private fun CapLine(cap: Int, key: String) {
    Body(stringResource(R.string.native_ui_connections_cap_line, cap), tag = "home_cap_line_$key")
}

/** The add label names the device that gets added: the role's peer, "another" once one exists. */
@Composable
internal fun addLabel(role: Role, hasRows: Boolean, tag: String): ControlLabel =
    ControlLabel(
        stringResource(
            when {
                role == Role.PARENT && hasRows -> R.string.native_ui_connections_add_baby_more
                role == Role.PARENT -> R.string.native_ui_connections_add_baby
                hasRows -> R.string.native_ui_connections_add_parent_more
                else -> R.string.native_ui_connections_add_parent
            }
        ),
        tag,
    )

@Composable
private fun RoleCardHeader(controller: AppController, spec: HomeRoleSpec, dialogs: RowDialogs) {
    val role = spec.role
    val focus = remember { FocusRequester() }
    // After a forget the focus lands here: the row it was on is gone.
    LaunchedEffect(dialogs.focusHeaderOf) {
        if (dialogs.focusHeaderOf == role) {
            dialogs.focusHeaderOf = null
            focus.requestFocus()
        }
    }
    Row(
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphIcon(
            if (role == Role.PARENT) Glyph.BELL else Glyph.MIC,
            MaterialTheme.colorScheme.primary,
            size = 24.dp,
        )
        Text(
            homeRoleTitle(role),
            Modifier.weight(1f)
                .focusRequester(focus)
                .focusable()
                .testTag("home_role_header_${role.tagKey()}")
                .semantics { heading() },
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurface,
        )
        if (spec.starred) FavouriteStar(controller, spec)
    }
    Body(roleHint(role))
}

/**
 * The favourite star: a switch. Filled in the primary colour on a tonal circle when this role opens
 * first, an outline otherwise, so the shape carries the state and not the colour alone. Theme
 * tokens only. Tapping the active star changes nothing.
 */
@Composable
private fun FavouriteStar(controller: AppController, spec: HomeRoleSpec) {
    val name = stringResource(R.string.native_ui_role_favourite) + ", " + homeRoleTitle(spec.role)
    val state =
        if (spec.isDefault) stringResource(R.string.native_ui_role_default_on)
        else stringResource(R.string.native_ui_role_default_off, roleTitle(spec.role))
    Box(
        Modifier.size(48.dp)
            .testTag("role_default_star_${spec.role.tagKey()}")
            .semantics {
                contentDescription = name
                stateDescription = state
            }
            .toggleable(
                value = spec.isDefault,
                role = SemanticsRole.Switch,
                onValueChange = { if (!spec.isDefault) controller.setDefaultRole(spec.role) },
            ),
        contentAlignment = Alignment.Center,
    ) {
        val scheme = MaterialTheme.colorScheme
        Box(
            if (spec.isDefault)
                Modifier.size(40.dp).background(scheme.primaryContainer, CircleShape)
            else Modifier.size(40.dp),
            contentAlignment = Alignment.Center,
        ) {
            GlyphIcon(
                if (spec.isDefault) Glyph.STAR else Glyph.STAR_OUTLINE,
                if (spec.isDefault) scheme.primary else scheme.onSurfaceVariant,
            )
        }
    }
}

/** The list label ("Paired parent devices") and the rows, divided by hairlines. */
@Composable
internal fun RoleList(controller: AppController, spec: HomeRoleSpec, dialogs: RowDialogs) {
    val role = spec.role
    val key = role.tagKey()
    val connections = spec.connections
    val today = controller.app.collectAsState().value.todayEpochDay
    Text(
        listLabel(role),
        Modifier.testTag("home_list_label_$key").semantics { heading() },
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Column(
        Modifier.fillMaxWidth().testTag("home_connections_$key").semantics {
            collectionInfo = CollectionInfo(connections.size, 1)
        }
    ) {
        connections.forEachIndexed { i, c ->
            if (i > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            ConnectionRow(
                ConnectionRowSpec(role, c, connectionLabel(c, connections, role), today),
                ConnectionRowActions(
                    dialogs,
                    onStart = { controller.startConnection(role, c.id) },
                    onAutoConnect = { on ->
                        if (on) controller.setDefaultConnection(role, c.id)
                        else controller.clearDefaultConnection(role)
                    },
                    onManager = { on -> controller.setConnectionManager(role, c.id, on) },
                    onAllow = { controller.letAnotherParentJoin() },
                ),
            )
        }
    }
}

/** The one add button of both roles and of the cap sheet: a tonal button with a leading plus. */
@Composable
internal fun AddConnectionButton(
    label: ControlLabel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    FilledTonalButton(
        onClick,
        modifier.fillMaxWidth().heightIn(min = 56.dp).testTag(label.tag),
        enabled = enabled,
    ) {
        GlyphIcon(Glyph.PLUS, MaterialTheme.colorScheme.onSecondaryContainer, size = 20.dp)
        Spacer(Modifier.size(8.dp))
        Text(label.text, style = MaterialTheme.typography.titleMedium)
    }
}

/** The end of the Home list: how to cut off a lost device, and "Forget all connections". */
@Composable
internal fun LostDeviceEnd(dialogs: RowDialogs) {
    Body(
        stringResource(R.string.native_ui_connections_lost_device_hint),
        tag = "home_lost_device_hint",
    )
    QuietButton(
        ControlLabel(stringResource(R.string.native_ui_forget_all_action), "home_forget_all"),
        { dialogs.forgettingAll = true },
        modifier = Modifier.fillMaxWidth(),
    )
}
