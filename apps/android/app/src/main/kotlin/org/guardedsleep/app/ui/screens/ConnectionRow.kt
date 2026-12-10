package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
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
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.MinTouch
import org.guardedsleep.app.ui.common.lastUsedText
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role

/** One saved connection together with the role it belongs to (its rows act on that role). */
internal data class ConnectionRef(val role: Role, val id: ConnectionId)

internal fun Role.tagKey(): String = name.lowercase()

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
)

/**
 * One saved connection (`manage-saved-connections` design §1): the name and the last-used line on
 * top, a strip below with the Start pill, the pencil, the trash and, on the parent, the ⋮. The row
 * outside its buttons starts the connection. Every button is 48 dp with 8 dp between them, and the
 * strip wraps instead of clipping. TalkBack gets the same three actions on the row itself.
 */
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
    Column(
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
            .testTag("connection_row_$key"),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text(
            spec.label,
            // Its own merging node, so the row's click merge does not swallow the name's tag.
            Modifier.semantics(mergeDescendants = true) {}.testTag("home_connection_name_$key"),
            style = MaterialTheme.typography.titleLarge,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Body(
            lastUsedText(
                LocalResources.current,
                spec.connection.lastUsedDay,
                spec.today,
            ),
            Modifier.semantics(mergeDescendants = true) {},
            tag = "connection_last_used_$key",
        )
        ConnectionButtons(
            RowButtonsSpec(key, spec, renameLabel, forgetLabel, moreLabel),
            RowButtonsActions(rename, forget, pencilFocus, menu, actions.onAutoConnect),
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

/** The strip below the name: Start pill, pencil, trash and, on the parent, the ⋮ with its menu. */
@Composable
private fun ConnectionButtons(spec: RowButtonsSpec, actions: RowButtonsActions) {
    val key = spec.key
    var menuOpen by actions.menu
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        StartPill(key, spec.row.connection.selected)
        GlyphButton(
            GlyphLabel(Glyph.PENCIL, spec.renameLabel, "connection_rename_button_$key"),
            actions.rename,
            Modifier.focusRequester(actions.pencilFocus),
        )
        // A parent that the hub has connected right now is not forgotten; it says why instead.
        if (spec.row.connection.connected) {
            Body(
                stringResource(R.string.native_ui_connections_connected_locked),
                Modifier.semantics(mergeDescendants = true) {},
                tag = "connection_connected_note_$key",
            )
        } else {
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

/** The pill names what a tap does; the selected connection is the filled one. */
@Composable
private fun StartPill(key: String, selected: Boolean) {
    Surface(
        Modifier.semantics(mergeDescendants = true) {}
            .testTag("home_start_$key")
            .heightIn(min = MinTouch)
            .widthIn(min = MinTouch),
        shape = RoundedCornerShape(50),
        color =
            if (selected) MaterialTheme.colorScheme.primary
            else MaterialTheme.colorScheme.secondaryContainer,
    ) {
        Box(contentAlignment = Alignment.Center) {
            Text(
                stringResource(R.string.native_ui_home_start),
                Modifier.padding(horizontal = 20.dp, vertical = 12.dp),
                style = MaterialTheme.typography.titleMedium,
                color =
                    if (selected) MaterialTheme.colorScheme.onPrimary
                    else MaterialTheme.colorScheme.onSecondaryContainer,
            )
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
