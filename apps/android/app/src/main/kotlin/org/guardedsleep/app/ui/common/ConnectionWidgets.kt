package org.guardedsleep.app.ui.common

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role

/**
 * Custom unit name, or null so copy can use the grammatically correct "the baby unit" form. Over
 * the lock screen it is the neutral "Baby device" (`lock-screen-status`, design D5).
 */
@Composable
internal fun customPeerName(peerName: String?): String? =
    if (LocalOverKeyguard.current) stringResource(R.string.native_ui_common_baby_unit_default)
    else peerName?.takeIf { it.isNotBlank() }

@Composable
internal fun peerDisplayName(peerName: String?, parentSide: Boolean): String =
    customPeerName(peerName)
        ?: stringResource(
            if (parentSide) R.string.native_ui_common_baby_unit_default
            else R.string.native_ui_common_parent_unit_default
        )

/**
 * The stored name. Only a record saved before default names existed has none; it reads like a
 * default, numbered by its place so two such records differ.
 */
@Composable
internal fun connectionLabel(c: ConnectionUi, all: List<ConnectionUi>, role: Role?): String {
    c.name?.let {
        return it
    }
    val n = all.indexOfFirst { it.id == c.id } + 1
    val baby = role != Role.BABY
    return if (n <= 1) {
        stringResource(
            if (baby) R.string.native_ui_connections_default_baby
            else R.string.native_ui_connections_default_parent
        )
    } else {
        stringResource(
            if (baby) R.string.native_ui_connections_default_baby_n
            else R.string.native_ui_connections_default_parent_n,
            n,
        )
    }
}

/** [text] cut to [ConnectionUi.MAX_NAME_LENGTH] code points (never inside a surrogate pair). */
internal fun limitName(text: String): String =
    if (text.codePointCount(0, text.length) <= ConnectionUi.MAX_NAME_LENGTH) text
    else text.substring(0, text.offsetByCodePoints(0, ConnectionUi.MAX_NAME_LENGTH))

/** The connection name input; the text is cut to the store's length in code points. */
@Composable
internal fun ConnectionNameField(
    text: String,
    onTextChange: (String) -> Unit,
    invalid: Boolean,
    tag: String,
) {
    OutlinedTextField(
        value = text,
        // Counted in code points like the store, so an emoji is not cut early.
        onValueChange = { onTextChange(limitName(it)) },
        label = { Text(stringResource(R.string.native_ui_connections_name_label)) },
        isError = invalid,
        supportingText =
            if (invalid) {
                { Text(stringResource(R.string.native_ui_connections_name_invalid)) }
            } else null,
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag(tag),
    )
}

/**
 * Asks for a new local connection name; the name never leaves this phone. Save is off for an empty
 * or unchanged name (trimmed); the controller can still refuse, which shows the hint.
 */
@Composable
internal fun RenameDialog(
    initial: String,
    onSave: (String) -> Boolean,
    onDismiss: () -> Unit,
) {
    var text by remember { mutableStateOf(initial) }
    var invalid by remember { mutableStateOf(false) }
    val trimmed = text.trim()
    val title = stringResource(R.string.native_ui_connections_rename_title)
    DialogFrame("rename_dialog", title, onDismiss) {
        ConnectionNameField(
            text,
            {
                text = it
                invalid = false
            },
            invalid,
            "rename_dialog_field",
        )
        // Equal size, side by side; nothing is pre-selected.
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_connections_rename_cancel),
                    "rename_dialog_cancel",
                ),
                onDismiss,
                modifier = Modifier.weight(1f).heightIn(min = PrimaryHeight),
            )
            PrimaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_connections_rename_save),
                    "rename_dialog_save",
                ),
                { if (onSave(trimmed)) onDismiss() else invalid = true },
                modifier = Modifier.weight(1f),
                enabled = trimmed.isNotEmpty() && trimmed != initial.trim(),
            )
        }
    }
}
