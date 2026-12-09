package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.ConfirmDialog
import org.guardedsleep.app.ui.common.ConfirmSpec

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

/** The confirmation before a saved connection is forgotten. */
@Composable
internal fun ForgetConnectionDialog(
    title: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    note: String? = null,
) {
    ConfirmDialog(
        ConfirmSpec(
            tag = "dialog_forget",
            title = title,
            body = stringResource(R.string.native_ui_forget_body),
            confirmText = stringResource(R.string.native_ui_forget_confirm),
            cancelText = stringResource(R.string.native_ui_common_cancel),
            confirmTag = "dialog_forget_confirm",
            cancelTag = "dialog_forget_cancel",
            note = note,
        ),
        onConfirm,
        onDismiss,
    )
}
