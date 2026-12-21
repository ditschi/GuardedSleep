package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.model.DevSettings

/**
 * Developer sound section of the dev build (`spike-sound-classification`): two switches, export and
 * delete. The release source set holds a stub with the same name that renders nothing, so alpha and
 * release builds show no developer settings.
 */
@Composable
internal fun DevSettingsSection(settings: DevSettings?) {
    if (settings == null) return
    val s = settings.state.collectAsState().value
    var reviewing by remember { mutableStateOf(false) }
    if (reviewing) {
        DevReviewScreen(settings) { reviewing = false }
        return
    }
    Section(R.string.native_dev_title, "dev_sound_section") {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (!s.engineAvailable) {
                Body(
                    stringResource(R.string.native_dev_model_missing),
                    tag = "dev_sound_model_missing",
                )
            }
            SwitchRow(
                ControlLabel(stringResource(R.string.native_dev_keep_awake), "dev_keep_awake"),
                s.keepAwake,
                settings::setKeepAwake,
            )
            SwitchRow(
                ControlLabel(stringResource(R.string.native_dev_classify), "dev_sound_classify"),
                s.classify,
            ) { on ->
                if (s.engineAvailable) settings.setClassify(on)
            }
            SwitchRow(
                ControlLabel(
                    stringResource(R.string.native_dev_keep_audio),
                    "dev_sound_keep_audio",
                ),
                s.keepAudio,
                settings::setKeepAudio,
            )
            Body(
                stringResource(R.string.native_dev_counts, s.entryCount, s.snippetCount),
                tag = "dev_sound_counts",
            )
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_review_open), "dev_review_open"),
                { reviewing = true },
            )
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_export), "dev_sound_export"),
                settings::export,
            )
            if (s.exported) {
                Body(stringResource(R.string.native_dev_exported), tag = "dev_sound_exported")
            }
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_delete), "dev_sound_delete"),
                settings::deleteAll,
                destructive = true,
            )
        }
    }
}
