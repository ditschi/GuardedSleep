package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ConfirmDialog
import org.guardedsleep.app.ui.common.ConfirmSpec
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.DialogFrame
import org.guardedsleep.app.ui.common.EqualButtons
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.model.Role

/** The warning before the Advanced settings are switched on. */
@Composable
internal fun AdvancedWarningDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        ConfirmSpec(
            tag = "dialog_advanced",
            title = stringResource(R.string.native_ui_settings_advanced_warning_title),
            body = stringResource(R.string.native_ui_settings_advanced_warning_body),
            confirmText = stringResource(R.string.native_ui_settings_advanced_confirm),
            cancelText = stringResource(R.string.native_ui_settings_advanced_cancel),
            confirmTag = "dialog_advanced_confirm",
            cancelTag = "dialog_advanced_cancel",
            destructive = false,
        ),
        onConfirm,
        onDismiss,
    )
}

/**
 * What the forget confirmation needs to say: the row's name and side, and whether it is the
 * default.
 */
internal data class ForgetSpec(val name: String, val side: Role, val isDefault: Boolean)

/**
 * The confirmation before a saved connection is forgotten (`device-setup`): Keep and Forget as
 * equal-weight buttons, nothing focused at first. The body depends on the side: the baby device
 * does not tell the parent device.
 */
@Composable
internal fun ForgetConnectionDialog(
    spec: ForgetSpec,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val body =
        if (spec.side == Role.PARENT)
            stringResource(R.string.native_ui_forget_body_parent_side, spec.name)
        else stringResource(R.string.native_ui_forget_body_baby_side, spec.name)
    DialogFrame(
        "dialog_forget",
        stringResource(R.string.native_ui_forget_title, spec.name),
        onDismiss,
    ) {
        Body(body, tag = "dialog_forget_body")
        if (spec.isDefault) {
            Body(
                stringResource(R.string.native_ui_forget_default_note, spec.name),
                tag = "dialog_forget_default_note",
            )
        }
        EqualButtons {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_forget_keep),
                    "dialog_forget_cancel",
                ),
                onDismiss,
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_forget_confirm),
                    "dialog_forget_confirm",
                ),
                onConfirm,
                destructive = true,
            )
        }
    }
}

/**
 * The confirmation before every saved connection of both roles is forgotten (`device-setup`): the
 * counts of baby and parent devices, Keep and Forget all as equal-weight buttons. [onConfirm]
 * returns false when something could not be deleted; the dialog then says so and stays open.
 */
@Composable
internal fun ForgetAllDialog(
    babies: Int,
    parents: Int,
    onConfirm: () -> Boolean,
    onDismiss: () -> Unit,
) {
    var failed by remember { mutableStateOf(false) }
    DialogFrame(
        "dialog_forget_all",
        stringResource(R.string.native_ui_forget_all_title),
        onDismiss,
    ) {
        Body(
            stringResource(
                R.string.native_ui_forget_all_body,
                pluralStringResource(R.plurals.native_ui_forget_all_baby_devices, babies, babies),
                pluralStringResource(
                    R.plurals.native_ui_forget_all_parent_devices,
                    parents,
                    parents,
                ),
            ),
            tag = "dialog_forget_all_body",
        )
        if (failed) {
            Body(
                stringResource(R.string.native_ui_forget_all_failed),
                tag = "dialog_forget_all_failed",
            )
        }
        EqualButtons {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_forget_keep),
                    "dialog_forget_all_cancel",
                ),
                onDismiss,
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_forget_all_confirm),
                    "dialog_forget_all_confirm",
                ),
                { failed = !onConfirm() },
                destructive = true,
            )
        }
    }
}

/**
 * Shown instead of the forget confirmation while the baby unit monitors (`device-setup`): its
 * running session serves every saved parent, so none can be forgotten until Stop. Shared by every
 * list that offers a baby parent's trash.
 */
@Composable
internal fun BabyMonitoringLockedDialog(onClose: () -> Unit) {
    DialogFrame(
        "connection_baby_monitoring_dialog",
        stringResource(R.string.native_ui_connections_baby_monitoring_locked),
        onClose,
    ) {
        EqualButtons {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_common_close),
                    "connection_baby_monitoring_close",
                ),
                onClose,
            )
        }
    }
}
