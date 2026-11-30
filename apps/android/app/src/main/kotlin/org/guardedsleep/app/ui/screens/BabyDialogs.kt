package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.ConfirmDialog
import org.guardedsleep.app.ui.common.ConfirmSpec

/** The confirmation before the baby unit stops monitoring. */
@Composable
internal fun StopBabyDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        ConfirmSpec(
            tag = "dialog_stop",
            title = stringResource(R.string.native_ui_stop_title),
            body = stringResource(R.string.native_ui_stop_baby_body),
            confirmText = stringResource(R.string.native_ui_stop_confirm),
            cancelText = stringResource(R.string.native_ui_stop_cancel),
            confirmTag = "dialog_stop_confirm",
            cancelTag = "dialog_stop_cancel",
        ),
        onConfirm,
        onDismiss,
    )
}

/** The confirmation before the kiosk lock is lifted. */
@Composable
internal fun UnlockBabyDialog(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    ConfirmDialog(
        ConfirmSpec(
            tag = "dialog_unlock",
            title = stringResource(R.string.native_ui_kiosk_unlock_confirm_title),
            body = stringResource(R.string.native_ui_kiosk_unlock_confirm_body),
            confirmText = stringResource(R.string.native_ui_kiosk_unlock_confirm),
            cancelText = stringResource(R.string.native_ui_kiosk_unlock_cancel),
            confirmTag = "dialog_unlock_confirm",
            cancelTag = "dialog_unlock_cancel",
            destructive = false,
        ),
        onConfirm,
        onDismiss,
    )
}
