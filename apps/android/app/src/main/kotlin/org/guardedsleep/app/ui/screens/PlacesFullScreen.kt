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
 * The notice of a parent the baby device refused because its places are taken. It replaces the
 * monitoring screen (the core already stopped monitoring); OK clears it and returns to Home. The
 * text names no connection.
 */
@Composable
internal fun PlacesFullScreen(controller: AppController) {
    ScreenRoot("parent_places_full_screen") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Title(stringResource(R.string.native_ui_parent_places_full), "parent_places_full_text")
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_common_ok), "parent_places_full_ok"),
                onClick = { controller.acknowledgePlacesFull() },
            )
        }
    }
}
