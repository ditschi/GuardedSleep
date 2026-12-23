package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role as SemanticsRole
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AddedClock
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.addedText
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.lastUsedText
import org.guardedsleep.app.ui.common.rememberWallNow
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.ParentDeviceStatus
import org.guardedsleep.app.ui.model.Role

/** One saved connection together with the role it belongs to (its rows act on that role). */
internal data class ConnectionRef(val role: Role, val id: ConnectionId)

internal fun Role.tagKey(): String = name.lowercase()

/** The role's one-word name: "Baby device" or "Parent device". */
@Composable
internal fun roleTitle(role: Role): String =
    stringResource(
        if (role == Role.BABY) R.string.native_ui_role_baby_title
        else R.string.native_ui_role_parent_title
    )

/** The Home card title: "As baby device" or "As parent device". */
@Composable
internal fun homeRoleTitle(role: Role): String =
    stringResource(
        if (role == Role.PARENT) R.string.native_ui_home_as_parent
        else R.string.native_ui_home_as_baby
    )

/** What the role does, under its card title. */
@Composable
internal fun roleHint(role: Role): String =
    stringResource(
        if (role == Role.PARENT) R.string.native_ui_role_parent_hint
        else R.string.native_ui_role_baby_hint
    )

/** The label above a card's list: it names the role of the rows, the other device kind. */
@Composable
internal fun listLabel(role: Role): String =
    stringResource(
        if (role == Role.PARENT) R.string.native_ui_home_list_babies
        else R.string.native_ui_home_list_parents
    )

/**
 * The dialogs the connection rows open and the focus they hand back; a screen shows them once, at
 * its root, because a dialog is a full-size overlay and cannot sit inside a row.
 */
@Stable
internal class RowDialogs {
    var renaming by mutableStateOf<ConnectionRef?>(null)
    var forgetting by mutableStateOf<ConnectionRef?>(null)

    /** The "Forget all connections" confirmation is open. */
    var forgettingAll by mutableStateOf(false)

    /** The role whose cap sheet is open. */
    var capSheet by mutableStateOf<Role?>(null)

    /** The row whose pencil takes the focus once its rename dialog closed. */
    var focusPencilOf by mutableStateOf<ConnectionRef?>(null)

    /** The role whose header takes the focus after one of its connections was forgotten. */
    var focusHeaderOf by mutableStateOf<Role?>(null)
}

/** What a row shows: its role, the connection and the name shown for it. */
internal class ConnectionRowSpec(
    val role: Role,
    val connection: ConnectionUi,
    val label: String,
    /**
     * Today as a local epoch day (`AppState.todayEpochDay`), what the last-used line counts from.
     */
    val today: Int,
)

/** What a row can do: open the dialogs, start the connection, switch its automatic start. */
internal class ConnectionRowActions(
    val dialogs: RowDialogs,
    val onStart: () -> Unit,
    val onAutoConnect: (Boolean) -> Unit,
    /** Baby: lets this parent device manage the baby device, or not (`parent-manager-role`). */
    val onManager: (Boolean) -> Unit = {},
    /** Baby: "Allow" on a row that is not connected (`baby-parent-devices-list`). */
    val onAllow: () -> Unit = {},
)

/**
 * One saved connection on one line (`device-setup` "Buttons in the connection row"): the name and
 * the last-used line, then the pencil, the trash and, on the parent, the ⋮. The row outside its
 * buttons starts the connection. Every button is 48 dp with 8 dp between them; at a large font the
 * buttons wrap to a second line instead of clipping. TalkBack gets the same three actions on the
 * row itself.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ConnectionRow(spec: ConnectionRowSpec, actions: ConnectionRowActions) {
    val ref = ConnectionRef(spec.role, spec.connection.id)
    val key = "${spec.role.tagKey()}_${spec.connection.id}"
    val renameLabel = stringResource(R.string.native_ui_connections_rename, spec.label)
    val forgetLabel = stringResource(R.string.native_ui_connections_forget, spec.label)
    val moreLabel = stringResource(R.string.native_ui_connections_more, spec.label)
    val startLabel = stringResource(R.string.native_ui_home_start_connection, spec.label)
    val isParent = spec.role == Role.PARENT
    val menu = remember { mutableStateOf(false) }
    val pencilFocus = remember { FocusRequester() }
    LaunchedEffect(actions.dialogs.focusPencilOf) {
        if (actions.dialogs.focusPencilOf == ref) {
            actions.dialogs.focusPencilOf = null
            pencilFocus.requestFocus()
        }
    }
    val rename = { actions.dialogs.renaming = ref }
    val forget = { actions.dialogs.forgetting = ref }
    FlowRow(
        Modifier.fillMaxWidth()
            .heightIn(min = 64.dp)
            .clickable(role = SemanticsRole.Button, onClick = actions.onStart)
            .semantics(mergeDescendants = true) {
                contentDescription = startLabel
                customActions =
                    listOf(action(renameLabel, rename), action(forgetLabel, forget)) +
                        if (isParent) listOf(action(moreLabel) { menu.value = true })
                        else emptyList()
            }
            .padding(vertical = 8.dp)
            .testTag("connection_row_$key"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.Center,
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        // The actions drop to a second line when the text would get narrower than 120 dp.
        Column(
            Modifier.weight(1f).widthIn(min = 120.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            ConnectionTexts(spec, key)
        }
        if (spec.role == Role.BABY) {
            if (spec.connection.status?.offersAllow == true) {
                QuietButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_connections_allow_parent),
                        "connection_allow_button_$key",
                    ),
                    actions.onAllow,
                )
            }
            ManagerSwitch(key, spec.connection.manager, actions.onManager)
        }
        ConnectionButtons(
            RowButtonsSpec(key, spec, renameLabel, forgetLabel, moreLabel),
            RowButtonsActions(rename, forget, pencilFocus, menu, actions.onAutoConnect),
        )
    }
}

/** The name, the last-used line and, while the hub holds the parent, why it is not forgotten. */
@Composable
private fun ConnectionTexts(spec: ConnectionRowSpec, key: String) {
    Text(
        spec.label,
        // Its own merging node, so the row's click merge does not swallow the name's tag.
        Modifier.semantics(mergeDescendants = true) {}.testTag("home_connection_name_$key"),
        style = MaterialTheme.typography.titleMedium,
        fontWeight = FontWeight.SemiBold,
        // The selected connection (the one a tap starts) is the one in the accent colour.
        color =
            if (spec.connection.selected) MaterialTheme.colorScheme.primary
            else MaterialTheme.colorScheme.onSurfaceVariant,
    )
    val env = LocalUiEnv.current
    val resources = LocalResources.current
    val addedAt = spec.connection.addedAtMs
    val clock = AddedClock(addedAt, rememberWallNow().value, env.zone)
    Text(
        addedText(resources, clock, addedAt?.let { formatTime(it) } ?: "")
            ?: lastUsedText(resources, spec.connection.lastUsedDay, spec.today),
        Modifier.semantics(mergeDescendants = true) {}.testTag("connection_last_used_$key"),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    if (spec.connection.manager) {
        Text(
            stringResource(R.string.native_ui_connections_manager_label),
            Modifier.semantics(mergeDescendants = true) {}.testTag("connection_manager_label_$key"),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.primary,
        )
    }
    val status = spec.connection.status
    if (status != null && status != ParentDeviceStatus.CONNECTED) {
        Body(
            parentStatusText(status, spec.label),
            Modifier.semantics(mergeDescendants = true) {},
            tag = "connection_status_$key",
        )
    }
    if (spec.connection.connected) {
        Body(
            stringResource(R.string.native_ui_connections_connected_locked),
            Modifier.semantics(mergeDescendants = true) {},
            tag = "connection_connected_note_$key",
        )
    }
}

private class RowButtonsSpec(
    val key: String,
    val row: ConnectionRowSpec,
    val renameLabel: String,
    val forgetLabel: String,
    val moreLabel: String,
)

private class RowButtonsActions(
    val rename: () -> Unit,
    val forget: () -> Unit,
    val pencilFocus: FocusRequester,
    /** The ⋮ menu is open; the row's TalkBack action opens it too. */
    val menu: MutableState<Boolean>,
    val onAutoConnect: (Boolean) -> Unit,
)

private fun action(label: String, run: () -> Unit) =
    CustomAccessibilityAction(label) {
        run()
        true
    }

/** The buttons at the end of the row: pencil, trash and, on the parent, the ⋮ with its menu. */
@Composable
private fun ConnectionButtons(spec: RowButtonsSpec, actions: RowButtonsActions) {
    val key = spec.key
    var menuOpen by actions.menu
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphButton(
            GlyphLabel(Glyph.PENCIL, spec.renameLabel, "connection_rename_button_$key"),
            actions.rename,
            Modifier.focusRequester(actions.pencilFocus),
        )
        // A parent that the hub has connected right now is not forgotten (the note says why).
        if (!spec.row.connection.connected) {
            GlyphButton(
                GlyphLabel(Glyph.TRASH, spec.forgetLabel, "connection_forget_button_$key"),
                actions.forget,
            )
        }
        if (spec.row.role == Role.PARENT) {
            Box {
                GlyphButton(
                    GlyphLabel(Glyph.DOTS, spec.moreLabel, "connection_menu_button_$key"),
                    { menuOpen = true },
                )
                AutoConnectMenu(
                    menuOpen,
                    spec.row.connection.isDefault,
                    { menuOpen = false },
                    actions.onAutoConnect,
                )
            }
        }
    }
}

/** The ⋮ menu: one checkable item, "Connect automatically", wrapping the default mark. */
@Composable
private fun AutoConnectMenu(
    open: Boolean,
    isDefault: Boolean,
    onClose: () -> Unit,
    onAutoConnect: (Boolean) -> Unit,
) {
    DropdownMenu(open, onClose) {
        DropdownMenuItem(
            text = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(stringResource(R.string.native_ui_connections_auto_connect))
                    Checkbox(isDefault, null)
                }
            },
            onClick = {
                onClose()
                onAutoConnect(!isDefault)
            },
            modifier =
                Modifier.testTag("connection_auto_connect_item").semantics {
                    role = SemanticsRole.Checkbox
                    toggleableState = ToggleableState(isDefault)
                },
        )
    }
}

/** The baby's switch "May manage this baby device" with its one line; it works while monitoring. */
@Composable
private fun ManagerSwitch(key: String, on: Boolean, onChange: (Boolean) -> Unit) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 48.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                stringResource(R.string.native_ui_connections_manager_switch),
                Modifier.weight(1f),
                style = MaterialTheme.typography.bodyMedium,
            )
            Switch(on, onChange, Modifier.testTag("connection_manager_switch_$key"))
        }
        Body(
            stringResource(R.string.native_ui_connections_manager_hint),
            Modifier.semantics(mergeDescendants = true) {},
            tag = "connection_manager_hint_$key",
        )
    }
}

/**
 * The one sentence under a parent device row (`baby-parent-devices-list`). "Connected" keeps its
 * own note, which also says why the row cannot be forgotten; the row shows that note instead.
 */
@Composable
internal fun parentStatusText(status: ParentDeviceStatus, name: String): String =
    when (status) {
        ParentDeviceStatus.CONNECTED ->
            stringResource(R.string.native_ui_connections_connected_locked)
        ParentDeviceStatus.PLACES_FULL ->
            stringResource(R.string.native_ui_connections_status_places_full)
        ParentDeviceStatus.ALLOWED ->
            stringResource(R.string.native_ui_connections_status_allowed, name)
        ParentDeviceStatus.NOT_CONNECTED,
        ParentDeviceStatus.FAILED ->
            stringResource(R.string.native_ui_connections_status_not_connected)
        ParentDeviceStatus.RECONNECTING ->
            stringResource(R.string.native_ui_connections_status_reconnecting)
        ParentDeviceStatus.WAITING -> stringResource(R.string.native_ui_connections_status_waiting)
        ParentDeviceStatus.STOPPED_ON_PARENT ->
            stringResource(R.string.native_ui_connections_status_stopped)
        ParentDeviceStatus.NEEDS_PAIR_AGAIN ->
            stringResource(R.string.native_ui_connections_status_needs_pair_again)
    }
