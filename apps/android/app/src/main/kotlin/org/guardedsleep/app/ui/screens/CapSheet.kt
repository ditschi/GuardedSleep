package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.lastUsedText
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.connectionCap

/**
 * The cap sheet (`manage-saved-connections` design §2, `device-setup` "Cap sheet"): what a full
 * role says instead of pairing. It lists the role's connections, least recently used first (never
 * used before that), each with its trash, which opens the usual forget confirmation. The add action
 * is enabled once a slot is free and starts pairing only when tapped.
 */
@Composable
internal fun CapSheetHost(controller: AppController, dialogs: RowDialogs) {
    val role = dialogs.capSheet ?: return
    val app = controller.app.collectAsState().value
    val list = app.connectionsOf(role)
    val cap = app.connectionCap(role)
    val key = role.tagKey()
    val isParent = role == Role.PARENT
    val title =
        stringResource(
            if (isParent) R.string.native_ui_connections_cap_title_parent
            else R.string.native_ui_connections_cap_title_baby,
            cap,
        )
    SheetOverlay("cap_sheet_$key", title, onDismiss = { dialogs.capSheet = null }) {
        Body(
            stringResource(
                if (isParent) R.string.native_ui_connections_cap_body_parent
                else R.string.native_ui_connections_cap_body_baby
            ),
            tag = "cap_sheet_body_$key",
        )
        // A stable sort: ties keep their saved order.
        list
            .sortedBy { it.lastUsedDay ?: Int.MIN_VALUE }
            .forEach { c ->
                CapSheetRow(c, connectionLabel(c, list, role), app.todayEpochDay) {
                    dialogs.forgetting = ConnectionRef(role, c.id)
                }
            }
        SecondaryButton(
            ControlLabel(
                stringResource(
                    if (isParent) R.string.native_ui_connections_new_baby
                    else R.string.native_ui_connections_new_parent
                ),
                "cap_sheet_new_pairing_$key",
            ),
            {
                dialogs.capSheet = null
                controller.setUpNewDevices(role)
            },
            modifier = Modifier.fillMaxWidth(),
            enabled = list.size < cap,
        )
    }
}

@Composable
private fun CapSheetRow(c: ConnectionUi, label: String, today: Int, onForget: () -> Unit) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                label,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = MaterialTheme.colorScheme.onSurface,
            )
            Body(lastUsedText(LocalContext.current.resources, c.lastUsedDay, today))
        }
        GlyphButton(
            GlyphLabel(
                Glyph.TRASH,
                stringResource(R.string.native_ui_connections_forget, label),
                "cap_sheet_forget_${c.id.value}",
            ),
            onForget,
        )
    }
}
