package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.StatusLine
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.pauseEndedNoteShows
import org.guardedsleep.app.ui.common.statusLineOf

private val statusLineModifier =
    Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)

/**
 * The status line under the tool row: what this phone does now and when that changes. The case
 * comes from [statusLineOf]; this only words it. Plain text colour: it is neither a warning nor a
 * safety chip.
 */
@Composable
internal fun StatusLineView(frame: MonitorFrame) {
    // After a pause ended by itself the note stands in for the line for a few seconds.
    if (pauseEndedNoteShows(frame.p, frame.wall)) {
        Text(
            stringResource(R.string.native_ui_status_line_pause_ended),
            statusLineModifier.testTag("pause_ended_note"),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onBackground,
        )
        return
    }
    val line = statusLineOf(frame.p, frame.settings.defaultAlertSetting, frame.wall) ?: return
    Text(
        statusLineText(line),
        statusLineModifier.testTag("status_line"),
        style = MaterialTheme.typography.titleMedium,
        fontWeight = FontWeight.SemiBold,
        color = MaterialTheme.colorScheme.onBackground,
    )
}

@Composable
internal fun statusLineText(line: StatusLine): String =
    when (line) {
        StatusLine.AtOnce -> stringResource(R.string.native_ui_status_line_at_once)
        StatusLine.ScreenOnly -> stringResource(R.string.native_ui_status_line_screen_only)
        is StatusLine.Custom ->
            stringResource(R.string.native_ui_status_line_custom, alertStateLine(line.setting))
        // The rule is stated once, here: the pause banner no longer repeats it.
        is StatusLine.Paused ->
            stringResource(
                R.string.native_ui_pause_banner_until,
                formatTime(line.untilWallMs),
                line.quietMinutes.toString(),
            )
        StatusLine.Listening -> stringResource(R.string.native_ui_status_line_listening)
        StatusLine.NoiseNow -> stringResource(R.string.native_ui_status_line_noise_now)
    }
