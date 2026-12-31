package org.guardedsleep.app.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import org.guardedsleep.app.ui.common.SecureWindow
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.ReviewStats

/**
 * The review of stored sound snippets (`sound-classification`, debug builds only): the statistics
 * and the list of every recording ([DevReviewList]). The window carries the secure flag while it is
 * shown, nothing starts by itself, and there is no share or send control. The playback block lives
 * in the debug implementation of [DevSettings]; the disabled button only mirrors it.
 */
@Composable
internal fun DevReviewScreen(settings: DevSettings, onBack: () -> Unit) {
    SecureWindowWhileShown()
    // Innermost handler: system back leaves the review, not the developer page.
    BackHandler(onBack = onBack)
    DisposableEffect(settings) {
        settings.reviewOpen()
        onDispose { settings.reviewClose() }
    }
    val state = settings.review.collectAsState().value
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_dev_review_back), "dev_review_back"),
            onBack,
        )
        Section(R.string.native_dev_review_title, "dev_review_section") {
            Body(stringResource(R.string.native_dev_review_limit), tag = "dev_review_limit")
            if (!state.loading) ReviewStatsLines(state.stats)
        }
        DevReviewList(state, settings)
    }
}

/** The secure window reason "dev-review" while the review is composed. */
@Composable
private fun SecureWindowWhileShown() {
    val ctx = LocalContext.current
    DisposableEffect(ctx) {
        val window = ctx.findActivity()?.window
        window?.let { SecureWindow.hold(it, "dev-review") }
        onDispose { window?.let { SecureWindow.release(it, "dev-review") } }
    }
}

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
