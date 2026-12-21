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
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.OtherChildStateUi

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
            pauseEndNoteText(frame),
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
        // The time is stated once, here; the banner carries the rule.
        is StatusLine.Paused ->
            stringResource(R.string.native_ui_pause_quiet_until, formatTime(line.untilWallMs))
        is StatusLine.Gentle ->
            stringResource(R.string.native_ui_pause_gentle_note, formatTime(line.untilWallMs))
        StatusLine.Listening -> stringResource(R.string.native_ui_status_line_listening)
        StatusLine.NoiseNow -> stringResource(R.string.native_ui_status_line_noise_now)
        StatusLine.ChildQuestion,
        is StatusLine.OwnChild,
        is StatusLine.OtherChild -> childLineText(line)
    }

@Composable
private fun childLineText(line: StatusLine): String =
    when (line) {
        is StatusLine.OwnChild -> ownChildLine(line.state)
        is StatusLine.OtherChild -> otherChildLine(line.state)
        else -> stringResource(R.string.native_ui_child_question)
    }

/**
 * The note after Quiet ended: "Watching." after the parent's tap, the gentle start after an end at
 * its time, a breakthrough opens none. The core decides which; the contract carries the gentle end
 * only while it runs.
 */
@Composable
private fun pauseEndNoteText(frame: MonitorFrame): String {
    val gentleUntil = frame.p.softWindowUntilWallMs?.takeIf { it > frame.wall }
    return when {
        frame.p.pauseEndedByTap -> stringResource(R.string.native_ui_pause_watching_note)
        gentleUntil != null ->
            stringResource(R.string.native_ui_pause_gentle_note, formatTime(gentleUntil))
        else -> stringResource(R.string.native_ui_pause_breakthrough_note)
    }
}

@Composable
private fun ownChildLine(state: ChildStateUi): String {
    val until = state.untilWallMs
    return when {
        state.mode == ChildModeUi.STAY -> stringResource(R.string.native_ui_child_staying)
        until != null -> stringResource(R.string.native_ui_child_visit_until, formatTime(until))
        else -> stringResource(R.string.native_ui_child_go)
    }
}

@Composable
private fun otherChildLine(state: OtherChildStateUi): String {
    val name = state.name
    return when {
        state.mode == ChildModeUi.STAY && name != null ->
            stringResource(R.string.native_ui_child_stay_quiet_named, name)
        state.mode == ChildModeUi.STAY -> stringResource(R.string.native_ui_child_stay_quiet_anon)
        name != null -> stringResource(R.string.native_ui_child_quiet_named, name)
        else -> stringResource(R.string.native_ui_child_quiet_anon)
    }
}
