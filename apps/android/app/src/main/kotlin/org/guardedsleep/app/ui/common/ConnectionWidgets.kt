package org.guardedsleep.app.ui.common

import androidx.compose.foundation.layout.fillMaxWidth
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
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role

/** Custom unit name, or null so copy can use the grammatically correct "the baby unit" form. */
internal fun customPeerName(peerName: String?): String? = peerName?.takeIf { it.isNotBlank() }

@Composable
internal fun peerDisplayName(peerName: String?, parentSide: Boolean): String =
    customPeerName(peerName)
        ?: stringResource(
            if (parentSide) R.string.native_ui_common_baby_unit_default
            else R.string.native_ui_common_parent_unit_default
        )

/** The name the user chose, else a numbered default so two unnamed connections differ. */
@Composable
internal fun connectionLabel(c: ConnectionUi, all: List<ConnectionUi>, role: Role?): String =
    c.name
        ?: stringResource(
            if (role == Role.BABY) R.string.native_ui_connections_default_parent
            else R.string.native_ui_connections_default_baby,
            all.indexOfFirst { it.id == c.id } + 1,
        )

/** [text] cut to [ConnectionUi.MAX_NAME_LENGTH] code points (never inside a surrogate pair). */
internal fun limitName(text: String): String =
    if (text.codePointCount(0, text.length) <= ConnectionUi.MAX_NAME_LENGTH) text
    else text.substring(0, text.offsetByCodePoints(0, ConnectionUi.MAX_NAME_LENGTH))

/** Asks for a new local connection name; the name never leaves this phone. */
@Composable
internal fun RenameConnectionDialog(
    initial: String,
    onSave: (String) -> Boolean,
    onDismiss: () -> Unit,
) {
    var text by remember { mutableStateOf(initial) }
    var invalid by remember { mutableStateOf(false) }
    val title = stringResource(R.string.native_ui_connections_rename_title)
    DialogFrame("dialog_rename_connection", title, onDismiss) {
        OutlinedTextField(
            value = text,
            onValueChange = {
                // Counted in code points like the store, so an emoji is not cut early.
                text = limitName(it)
                invalid = false
            },
            label = { Text(stringResource(R.string.native_ui_connections_name_label)) },
            isError = invalid,
            supportingText =
                if (invalid) {
                    { Text(stringResource(R.string.native_ui_connections_name_invalid)) }
                } else null,
            singleLine = true,
            modifier = Modifier.fillMaxWidth().testTag("rename_connection_field"),
        )
        PrimaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_connections_save),
                "rename_connection_save",
            ),
            { if (onSave(text)) onDismiss() else invalid = true },
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_common_cancel),
                "rename_connection_cancel",
            ),
            onDismiss,
            modifier = Modifier.fillMaxWidth(),
            destructive = false,
        )
    }
}
