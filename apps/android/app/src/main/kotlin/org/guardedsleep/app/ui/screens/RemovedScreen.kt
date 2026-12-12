package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.model.AppController

/**
 * The card of a parent device a manager removed from the baby device (`parent-manager-role`). The
 * saved pairing is already gone; OK ends the run and returns to Home. The text names no device.
 */
@Composable
internal fun RemovedScreen(controller: AppController) {
    ScreenRoot("parent_removed_screen") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Title(stringResource(R.string.core_removed), "parent_removed_text")
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_common_ok), "parent_removed_ok"),
                onClick = { controller.acknowledgeRemoved() },
            )
        }
    }
}
