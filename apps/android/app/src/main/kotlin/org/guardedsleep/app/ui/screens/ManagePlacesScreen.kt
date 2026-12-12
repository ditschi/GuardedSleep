package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.DialogFrame
import org.guardedsleep.app.ui.common.LocalManageGate
import org.guardedsleep.app.ui.common.ManageAccess
import org.guardedsleep.app.ui.common.ManageGate
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ManageAnswerUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.ManagePlaceUi
import org.guardedsleep.app.ui.model.ManagePlacesUi

/** What the "Manage places" flow remembers on screen: the pending removal and the lock hint. */
@Stable
internal class ManageUiState {
    /** The place the confirm dialog asks about; null while no dialog shows. */
    var target by mutableStateOf<ManagePlaceUi?>(null)

    /** The device has no secure screen lock: the entry says so and sends nothing. */
    var noLock by mutableStateOf(false)
    var needsUnlock by mutableStateOf(false)

    /** Name of the last removed place, for "{name} was removed." (this screen only, no storage). */
    var removedName by mutableStateOf<String?>(null)
}

/**
 * The entry of the monitor: it opens the list only on an unlocked device with a secure screen lock,
 * checked at the tap (`parent-manager-role` "Managing places needs an unlocked device"). Over the
 * lock screen the gate asks the system to unlock and nothing else happens; the user taps again.
 */
@Composable
internal fun ManageEntry(
    entry: ManageEntryUi,
    controller: AppController,
    ui: MonitorUi,
) {
    if (entry == ManageEntryUi.HIDDEN) return
    val gate = LocalManageGate.current
    val available = entry == ManageEntryUi.AVAILABLE
    SecondaryButton(
        ControlLabel(
            stringResource(
                if (available) R.string.native_ui_manage_entry
                else R.string.native_ui_manage_needs_update
            ),
            "manage_places_entry",
        ),
        onClick = { if (available) openManage(gate, controller, ui) },
        modifier = Modifier.fillMaxWidth(),
        enabled = available,
    )
    if (ui.manage.noLock) {
        Body(stringResource(R.string.native_ui_manage_no_lock), tag = "manage_places_no_lock")
    }
    if (ui.manage.needsUnlock) {
        Body(stringResource(R.string.native_ui_manage_unlock_first), tag = "manage_places_unlock")
    }
}

private fun openManage(gate: ManageGate, controller: AppController, ui: MonitorUi) {
    ui.manage.noLock = false
    ui.manage.needsUnlock = false
    when (gate.check()) {
        ManageAccess.ALLOWED -> {
            ui.manage.target = null
            ui.sheet = ParentSheet.MANAGE
            controller.requestManagePlaces()
        }
        ManageAccess.NO_SECURE_LOCK -> ui.manage.noLock = true
        ManageAccess.NEEDS_UNLOCK -> ui.manage.needsUnlock = true
    }
}

/** The list sheet and, over it, the confirm dialog. */
@Composable
internal fun ManagePlacesSheet(
    places: ManagePlacesUi?,
    controller: AppController,
    ui: MonitorUi,
) {
    val dismiss = {
        ui.manage.target = null
        ui.sheet = null
    }
    SheetOverlay("manage_places_screen", stringResource(R.string.native_ui_manage_title), dismiss) {
        if (places == null) {
            Body(stringResource(R.string.native_ui_manage_loading), tag = "manage_places_loading")
        } else {
            ManageList(places, ui)
        }
        Body(stringResource(R.string.native_ui_manage_footer))
    }
    ui.manage.target?.let { ManageConfirmDialog(it, controller, ui) }
}

@Composable
private fun ManageList(places: ManagePlacesUi, ui: MonitorUi) {
    Body(
        stringResource(
            R.string.native_ui_manage_summary,
            places.connected.toString(),
            places.places.size.toString(),
            places.capacity.toString(),
        ),
        tag = "manage_places_summary",
    )
    places.places.forEach { place ->
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                placeLine(place),
                Modifier.weight(1f).testTag("manage_place_${place.id}"),
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurface,
            )
            if (place.removable) {
                SecondaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_common_remove),
                        "manage_remove_${place.id}",
                    ),
                    { ui.manage.target = place },
                    destructive = true,
                )
            }
        }
    }
    answerText(places.answer, ui.manage.removedName)?.let {
        Body(it, tag = "manage_places_answer", color = MaterialTheme.colorScheme.onSurface)
    }
}

/** The name the device sent itself, or its position; never a connection name. */
@Composable
private fun placeName(place: ManagePlaceUi): String =
    place.name.ifBlank {
        stringResource(R.string.native_ui_manage_fallback_name, place.position.toString())
    }

@Composable
private fun placeLine(place: ManagePlaceUi): String {
    val name = placeName(place)
    val named = if (place.you) stringResource(R.string.native_ui_manage_you_suffix, name) else name
    val state =
        stringResource(
            if (place.connected) R.string.native_ui_manage_connected
            else R.string.native_ui_manage_not_connected
        )
    val chip = if (place.manager) stringResource(R.string.native_ui_manage_manager_chip) else null
    return listOfNotNull(named, chip, state).joinToString(" · ")
}

@Composable
private fun answerText(answer: ManageAnswerUi?, removedName: String?): String? =
    when (answer) {
        null -> null
        ManageAnswerUi.REMOVED ->
            removedName?.let { stringResource(R.string.native_ui_manage_removed_done, it) }
        ManageAnswerUi.ONLY_BABY_DEVICE ->
            stringResource(R.string.native_ui_manage_only_baby_device)
        ManageAnswerUi.NO_MORE_CHANGES -> stringResource(R.string.native_ui_manage_no_more_changes)
    }

/**
 * Keep and Remove have the same size and weight: the safe choice is not made larger, because both
 * are plain answers to one question. The gate is checked again before anything is sent.
 */
@Composable
private fun ManageConfirmDialog(place: ManagePlaceUi, controller: AppController, ui: MonitorUi) {
    val gate = LocalManageGate.current
    val name = placeName(place)
    val close = { ui.manage.target = null }
    DialogFrame(
        "manage_dialog",
        stringResource(R.string.native_ui_manage_dialog_title, name),
        close,
    ) {
        Body(stringResource(R.string.native_ui_manage_dialog_body), tag = "manage_dialog_body")
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_manage_keep), "manage_dialog_keep"),
                close,
                Modifier.weight(1f),
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_common_remove),
                    "manage_dialog_remove",
                ),
                {
                    close()
                    if (gate.check() == ManageAccess.ALLOWED) {
                        ui.manage.removedName = name
                        controller.removeParentDevice(place.id)
                    } else {
                        ui.sheet = null
                    }
                },
                Modifier.weight(1f),
                destructive = true,
            )
        }
    }
}

/**
 * "A parent device was removed" with the changes of tonight, on the parent monitor and the baby
 * kiosk. It stays until OK and names no device (`parent-manager-role`).
 */
@Composable
internal fun RemovalNoticeCard(changes: Int, onOk: () -> Unit) {
    AppCard {
        Text(
            stringResource(R.string.native_ui_manage_notice),
            Modifier.testTag("removal_notice_title"),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
        )
        Body(
            pluralStringResource(R.plurals.native_ui_manage_notice_count, changes, changes),
            tag = "removal_notice_count",
        )
        QuietButton(
            ControlLabel(stringResource(R.string.native_ui_common_ok), "removal_notice_ok"),
            onOk,
        )
    }
}
