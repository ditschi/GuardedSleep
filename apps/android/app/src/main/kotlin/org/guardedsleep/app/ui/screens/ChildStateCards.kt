package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AdaptiveButtonRow
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.HoldRing
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.STAY_HOLD_MS
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.holdFor
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildNoteUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.OtherChildEndUi
import org.guardedsleep.app.ui.model.OtherChildEndUiNote
import org.guardedsleep.app.ui.model.OtherChildStateUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.StayArming

/*
 * The child state on the parent monitor (`one-quiet-rule`, `parent-alerts`): this device's own
 * card, the question, and the line about the other parent. The core decides everything; these
 * only render the contract and send the intents.
 */

/** The cards and lines of the child state, in the order the status line ranks them. */
@Composable
internal fun ChildStateCards(
    p: ParentMonitorState,
    controller: AppController,
) {
    val question = p.childQuestion
    val state = p.childState
    if (question != null) {
        ChildQuestionCard(question.otherName, state?.mode == ChildModeUi.VISIT, controller)
    }
    if (state != null) ChildStateCard(state, controller)
    p.childNote?.let { ChildNote(it) }
    p.otherChildState?.let { OtherChildLine(it, controller) }
    p.otherChildEnd?.let { OtherChildEndLine(it) }
}

@Composable
private fun ChildQuestionCard(otherName: String?, canStay: Boolean, controller: AppController) {
    AppCard(Modifier.testTag("child_question")) {
        Text(
            stringResource(R.string.native_ui_child_question),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
        )
        if (otherName != null) {
            Body(stringResource(R.string.native_ui_child_not_reached_named, otherName))
        }
        AdaptiveButtonRow {
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_child_yes), "child_question_yes"),
                { controller.confirmStillWithTheChild() },
            )
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_child_leave), "child_question_no"),
                { controller.leaveTheChild() },
            )
        }
        if (canStay) {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_child_stay), "child_question_stay"),
                { controller.stayWithTheChild() },
            )
        }
    }
}

@Composable
private fun ChildStateCard(state: ChildStateUi, controller: AppController) {
    AppCard(Modifier.testTag("child_state_card")) {
        Text(
            childStateTitle(state),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
        )
        if (state.nobodyElse) {
            Body(
                stringResource(R.string.native_ui_child_nobody_else),
                tag = "child_state_nobody_else",
            )
        }
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_child_leave), "child_state_leave"),
            { controller.leaveTheChild() },
        )
        if (state.mode == ChildModeUi.VISIT) StayHold(controller)
    }
}

@Composable
private fun childStateTitle(state: ChildStateUi): String {
    val until = state.untilWallMs
    return if (state.mode == ChildModeUi.VISIT && until != null) {
        stringResource(R.string.native_ui_child_visit_until, formatTime(until))
    } else if (state.mode == ChildModeUi.VISIT) {
        stringResource(R.string.native_ui_child_go)
    } else {
        stringResource(R.string.native_ui_child_staying)
    }
}

/**
 * "I'm staying with the child": a hold of one second with a filling ring; a short tap only shows
 * the hint. A screen reader cannot hold, so its click arms and a second click within 5 s confirms
 * (`StayArming`).
 */
@Composable
private fun StayHold(controller: AppController) {
    var holding by remember { mutableStateOf(false) }
    var armed by remember { mutableStateOf(false) }
    var hinted by remember { mutableStateOf(false) }
    val arming = remember { StayArming() }
    val intent = rememberUpdatedState(controller)
    Box(
        Modifier.fillMaxWidth()
            .heightIn(min = 56.dp)
            .background(MaterialTheme.colorScheme.secondaryContainer, RoundedCornerShape(22.dp))
            .semantics(mergeDescendants = true) {
                role = Role.Button
                onClick {
                    if (arming.activate(System.currentTimeMillis())) {
                        armed = false
                        intent.value.stayWithTheChild()
                    } else {
                        armed = true
                    }
                    true
                }
            }
            .pointerInput(Unit) {
                awaitEachGesture {
                    holdFor(
                        STAY_HOLD_MS,
                        { holding = it },
                        { hinted = true },
                        {
                            hinted = false
                            intent.value.stayWithTheChild()
                        },
                    )
                }
            }
            .testTag("child_state_stay"),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            stringResource(R.string.native_ui_child_stay),
            Modifier.padding(horizontal = 12.dp, vertical = 14.dp),
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.onSecondaryContainer,
            textAlign = TextAlign.Center,
        )
        if (holding) {
            HoldRing(
                Modifier.matchParentSize(),
                MaterialTheme.colorScheme.onSecondaryContainer,
                STAY_HOLD_MS,
                "child_state_stay_ring",
            )
        }
    }
    if (armed || hinted) {
        Body(
            stringResource(
                if (armed) R.string.native_ui_child_stay_armed
                else R.string.native_ui_child_stay_hint
            ),
            tag = "child_state_stay_hint",
        )
    }
}

private fun Modifier.matchParentSize(): Modifier = this.fillMaxWidth().heightIn(min = 56.dp)

@Composable
private fun ChildNote(note: ChildNoteUi) {
    val text =
        when (note) {
            is ChildNoteUi.NotReached ->
                note.otherName?.let {
                    stringResource(R.string.native_ui_child_not_reached_named, it)
                } ?: stringResource(R.string.native_ui_child_not_reached_anon)
            ChildNoteUi.Unconfirmed -> stringResource(R.string.native_ui_child_not_confirmed)
        }
    Body(text, tag = "child_state_note")
}

@Composable
private fun OtherChildLine(other: OtherChildStateUi, controller: AppController) {
    val name = other.name ?: stringResource(R.string.native_ui_child_other_parent)
    val until = other.untilWallMs
    val text =
        if (other.mode == ChildModeUi.VISIT && until != null) {
            stringResource(R.string.native_ui_child_other_visit_until, name, formatTime(until))
        } else if (other.mode == ChildModeUi.VISIT) {
            // The core's end time is filled when its field lands: no time is promised until then.
            stringResource(R.string.native_ui_child_other_visit, name)
        } else {
            stringResource(R.string.native_ui_child_other_stay, name)
        }
    AppCard(Modifier.testTag("other_child_state")) {
        Text(text, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_child_alerts_on),
                "other_child_alerts_on",
            ),
            { controller.alertsOn() },
        )
    }
}

@Composable
private fun OtherChildEndLine(end: OtherChildEndUiNote) {
    val name = end.name ?: stringResource(R.string.native_ui_child_other_parent)
    val text =
        when (end.end) {
            OtherChildEndUi.ENDED -> stringResource(R.string.native_ui_child_other_ended, name)
            OtherChildEndUi.UNCONFIRMED ->
                stringResource(R.string.native_ui_child_other_unconfirmed, name)
            OtherChildEndUi.LOST ->
                end.name?.let { stringResource(R.string.native_ui_child_other_lost_named, it) }
                    ?: stringResource(R.string.native_ui_child_other_lost_anon)
        }
    Body(text, tag = "other_child_note")
}
