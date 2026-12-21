package org.guardedsleep.app.ui.screens

import android.view.WindowManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.ReviewItem
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewPlayBlock
import org.guardedsleep.app.ui.model.ReviewState
import org.guardedsleep.app.ui.model.ReviewStats

/**
 * The review of stored sound snippets (`sound-label-review`, debug builds only): listen to one
 * snippet at a time, label it, read the statistics. The window carries the secure flag while it is
 * shown, nothing starts by itself, and there is no share or send control. The playback block lives
 * in the debug implementation of [DevSettings]; the disabled button only mirrors it.
 */
@Composable
internal fun DevReviewScreen(settings: DevSettings, onBack: () -> Unit) {
    SecureWindowWhileShown()
    DisposableEffect(settings) {
        settings.reviewOpen()
        onDispose { settings.reviewClose() }
    }
    val state = settings.review.collectAsState().value
    Section(R.string.native_dev_review_title, "dev_review_section") {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Body(stringResource(R.string.native_dev_review_limit), tag = "dev_review_limit")
            Body(
                stringResource(R.string.native_dev_review_plays_room),
                tag = "dev_review_plays_room",
            )
            ReviewStatsLines(state.stats)
            state.playBlock?.let { Body(blockText(it), tag = "dev_review_blocked") }
            val item = state.queue.firstOrNull()
            if (item == null) {
                Body(stringResource(R.string.native_dev_review_empty), tag = "dev_review_empty")
            } else {
                ReviewItemCard(item, state, settings)
            }
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_review_back), "dev_review_back"),
                onBack,
            )
        }
    }
}

/** FLAG_SECURE on the window while the review is composed; a flag set by others stays. */
@Composable
private fun SecureWindowWhileShown() {
    val ctx = LocalContext.current
    DisposableEffect(ctx) {
        val window = ctx.findActivity()?.window
        val had = window != null && window.attributes.flags and SECURE != 0
        window?.addFlags(SECURE)
        onDispose { if (!had) window?.clearFlags(SECURE) }
    }
}

private const val SECURE = WindowManager.LayoutParams.FLAG_SECURE

@Composable
private fun blockText(block: ReviewPlayBlock): String =
    stringResource(
        when (block) {
            ReviewPlayBlock.MONITORING -> R.string.native_dev_review_block_monitoring
            ReviewPlayBlock.CLASSIFY_ON -> R.string.native_dev_review_block_classify
        }
    )

/** Counts first, a percentage only where the stats object has one (30 or more labels). */
@Composable
private fun ReviewStatsLines(stats: ReviewStats) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier) {
        if (stats.labelled == 0) {
            Body(
                stringResource(
                    R.string.native_dev_review_no_truth,
                    stats.alertsScoredNotChild,
                    stats.alerts,
                ),
                tag = "dev_review_stat_no_truth",
            )
        } else {
            Body(
                stringResource(R.string.native_dev_review_labelled, stats.labelled, stats.snippets),
                tag = "dev_review_stat_labelled",
            )
            if (stats.childLabelled > 0) {
                Body(
                    stringResource(
                        R.string.native_dev_review_missed_child,
                        stats.childLabelled,
                        stats.childScoredNotChild,
                    ) + percentSuffix(stats.childMissPercent),
                    tag = "dev_review_stat_missed_child",
                )
            }
            if (stats.unsureLabelled > 0) {
                Body(
                    stringResource(R.string.native_dev_review_unsure_note, stats.unsureLabelled),
                    tag = "dev_review_stat_unsure",
                )
            }
            if (stats.alertedNotChild > 0) {
                Body(
                    stringResource(
                        R.string.native_dev_review_held_back,
                        stats.alertedNotChild,
                        stats.heldBack,
                    ) + percentSuffix(stats.heldBackPercent),
                    tag = "dev_review_stat_held_back",
                )
            }
            if (stats.childMissPercent == null) {
                Body(
                    stringResource(R.string.native_dev_review_few_labels),
                    tag = "dev_review_stat_few_labels",
                )
            }
        }
    }
}

@Composable
private fun percentSuffix(percent: Int?): String =
    if (percent == null) "" else " " + stringResource(R.string.native_dev_review_percent, percent)

@Composable
private fun ReviewItemCard(item: ReviewItem, state: ReviewState, settings: DevSettings) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        val seconds = (item.durationMs / 1000).toInt()
        Body(
            stringResource(
                if (item.alertSent) R.string.native_dev_review_item_alert
                else R.string.native_dev_review_item_no_alert,
                seconds,
            ),
            tag = "dev_review_item",
        )
        if (state.playing == item.base) {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_review_stop), "dev_review_stop"),
                settings::stopPlayback,
            )
        } else {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_dev_review_play), "dev_review_play"),
                { settings.play(item.base) },
                enabled = state.playBlock == null,
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for (choice in LabelChoice.entries) {
                SecondaryButton(
                    ControlLabel(stringResource(choice.text), choice.tag),
                    { settings.label(item.base, choice.label) },
                )
            }
        }
    }
}

private enum class LabelChoice(val label: ReviewLabel, val text: Int, val tag: String) {
    CHILD(ReviewLabel.CHILD, R.string.native_dev_review_child, "dev_review_label_child"),
    NOT_CHILD(
        ReviewLabel.NOT_CHILD,
        R.string.native_dev_review_not_child,
        "dev_review_label_not_child",
    ),
    UNSURE(ReviewLabel.UNSURE, R.string.native_dev_review_unsure, "dev_review_label_unsure"),
}
