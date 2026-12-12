package org.guardedsleep.app.ui.common

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.theme.AlertPalette

/** One cause: its line, the first step (always visible) and the further steps (folded). */
private data class CauseCopy(
    @StringRes val line: Int?,
    @StringRes val step: Int,
    val more: List<Int>,
)

private val CORE_MESSAGES =
    mapOf(
        CauseHint.PAIR_AGAIN to R.string.core_pair_again,
        CauseHint.BABY_UNRECOGNISED to R.string.core_baby_unrecognised,
        CauseHint.BABY_UNREACHABLE to R.string.core_baby_unreachable,
    )

private fun causeCopyOf(hint: CauseHint?): CauseCopy =
    when (hint) {
        CauseHint.PEER_ABSENT ->
            CauseCopy(
                R.string.native_ui_conn_alert_cause_peer_absent_line,
                R.string.native_ui_conn_alert_cause_peer_absent_step,
                // Last, because it is a rare cause: power and the app come first.
                listOf(
                    R.string.native_ui_conn_alert_cause_peer_absent_more,
                    R.string.native_ui_conn_alert_cause_peer_absent_forgotten_step,
                ),
            )
        CauseHint.SERVER_UNREACHABLE ->
            CauseCopy(
                R.string.native_ui_conn_alert_cause_server_unreachable_line,
                R.string.native_ui_conn_alert_cause_server_unreachable_step,
                listOf(R.string.native_ui_conn_alert_cause_server_unreachable_more),
            )
        CauseHint.LAN_UNREACHABLE ->
            CauseCopy(
                R.string.native_ui_conn_alert_cause_lan_unreachable_line,
                R.string.native_ui_conn_alert_cause_lan_unreachable_step,
                listOf(R.string.native_ui_conn_alert_cause_lan_unreachable_more),
            )
        CauseHint.MEDIA_BLOCKED ->
            CauseCopy(
                R.string.native_ui_conn_alert_cause_media_blocked_line,
                R.string.native_ui_conn_alert_cause_media_blocked_step,
                listOf(R.string.native_ui_conn_alert_cause_media_blocked_more),
            )
        CauseHint.SIGNAL_TOO_LARGE ->
            CauseCopy(
                R.string.native_ui_conn_alert_cause_signal_too_large_line,
                R.string.native_ui_conn_alert_cause_signal_too_large_step,
                emptyList(),
            )
        // Pairing causes name the fix in the core's own message; there is nothing to fold.
        CauseHint.PAIR_AGAIN,
        CauseHint.BABY_UNRECOGNISED,
        CauseHint.BABY_UNREACHABLE -> CauseCopy(null, CORE_MESSAGES.getValue(hint), emptyList())
        null ->
            CauseCopy(
                null,
                R.string.native_ui_help_reconnect_step1,
                listOf(
                    R.string.native_ui_help_reconnect_step2,
                    R.string.native_ui_help_reconnect_step3,
                ),
            )
    }

/**
 * The troubleshooter card of a connection alert (`connection-status` "Troubleshooter
 * presentation"): one cause line, step 1 visible, "Try now" and further steps behind a disclosure
 * button that carries its expanded state. Focus moves to the first extra step when it opens.
 */
@Composable
fun CauseCard(
    hint: CauseHint?,
    palette: AlertPalette,
    onTryNow: () -> Unit,
    modifier: Modifier = Modifier,
    placesTaken: Boolean = false,
) {
    val copy = causeCopyOf(hint)
    var open by remember { mutableStateOf(false) }
    Column(
        modifier
            .fillMaxWidth()
            .background(palette.surface, RoundedCornerShape(16.dp))
            .padding(16.dp)
            .testTag("link_alarm_cause_card"),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        CauseLineOrPlaces(placesTaken, copy.line, palette)
        Text(
            stringResource(copy.step),
            Modifier.testTag("link_alarm_step"),
            style = MaterialTheme.typography.bodyLarge,
            color = palette.onVariant,
        )
        AskToJoinLine(placesTaken || hint == CauseHint.PEER_ABSENT, palette)
        if (open) MoreSteps(copy.more, palette)
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_link_try_now), "link_alarm_try_now"),
            onTryNow,
            modifier = Modifier.fillMaxWidth(),
        )
        if (copy.more.isNotEmpty()) MoreStepsToggle(open) { open = !open }
    }
}

/** The places-taken line wins over the hint's own cause line, which may be absent. */
@Composable
private fun CauseLineOrPlaces(placesTaken: Boolean, line: Int?, palette: AlertPalette) {
    if (placesTaken) PlacesTakenLine(palette) else if (line != null) CauseLine(line, palette)
}

@Composable
private fun AskToJoinLine(show: Boolean, palette: AlertPalette) {
    if (!show) return
    Text(
        stringResource(R.string.native_ui_troubleshoot_ask_to_join),
        Modifier.testTag("link_alarm_ask_to_join"),
        style = MaterialTheme.typography.bodyLarge,
        color = palette.onVariant,
    )
}

/** The places of the baby device are taken: the cause line names no connection. */
@Composable
private fun PlacesTakenLine(palette: AlertPalette) {
    Text(
        stringResource(R.string.native_ui_conn_alert_cause_label).uppercase(),
        style = MaterialTheme.typography.labelMedium,
        color = palette.accent,
    )
    Text(
        stringResource(R.string.native_ui_parent_places_taken_cause),
        Modifier.testTag("link_alarm_places_taken_line"),
        style = MaterialTheme.typography.titleMedium,
        color = palette.onBackground,
    )
}

@Composable
private fun CauseLine(line: Int, palette: AlertPalette) {
    Text(
        stringResource(R.string.native_ui_conn_alert_cause_label).uppercase(),
        style = MaterialTheme.typography.labelMedium,
        color = palette.accent,
    )
    Text(
        stringResource(line),
        Modifier.testTag("link_alarm_cause"),
        style = MaterialTheme.typography.titleMedium,
        color = palette.onBackground,
    )
}

/** The further steps; focus moves to the first one when they open. */
@Composable
private fun MoreSteps(steps: List<Int>, palette: AlertPalette) {
    val firstMore = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { firstMore.requestFocus() } }
    steps.forEachIndexed { i, res ->
        Text(
            stringResource(res),
            (if (i == 0) Modifier.focusRequester(firstMore).focusable() else Modifier).testTag(
                "link_alarm_more_$i"
            ),
            style = MaterialTheme.typography.bodyLarge,
            color = palette.onVariant,
        )
    }
}

@Composable
private fun MoreStepsToggle(open: Boolean, onToggle: () -> Unit) {
    QuietButton(
        ControlLabel(
            stringResource(
                if (open) R.string.native_ui_conn_alert_fewer_steps
                else R.string.native_ui_conn_alert_more_steps
            ),
            "link_alarm_more_steps",
        ),
        onToggle,
        modifier =
            Modifier.semantics {
                // A disclosure button: the screen reader hears whether it is open.
                if (open) collapse { true } else expand { true }
            },
    )
}
