@file:OptIn(ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.text.DateFormat
import java.util.Date
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.formatClock
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.ReviewItem
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewState
import org.guardedsleep.app.ui.model.SoundGroup

/** Cards composed at once: the settings page is not a lazy list and the store holds hundreds. */
private const val PAGE = 25

private enum class Rated(val text: Int, val tag: String, val matches: (ReviewItem) -> Boolean) {
    ALL(R.string.native_dev_review_filter_all, "dev_review_filter_all", { true }),
    NOT_RATED(
        R.string.native_dev_review_filter_not_rated,
        "dev_review_filter_not_rated",
        { it.label == null },
    ),
    RATED(
        R.string.native_dev_review_filter_rated,
        "dev_review_filter_rated",
        { it.label != null },
    ),
}

/**
 * What the list shows. [kept] are recordings rated since the filter was last chosen: they stay in
 * place although they no longer match, so a wrong tap can be corrected where it happened.
 */
private data class ListFilter(
    val rated: Rated = Rated.ALL,
    val group: SoundGroup? = null,
    val kept: Set<String> = emptySet(),
    val limit: Int = PAGE,
) {
    fun shows(item: ReviewItem): Boolean =
        (group == null || item.group == group) && (rated.matches(item) || item.base in kept)
}

/** Every recording, newest first, with the two filters; each card plays and rates itself. */
@Composable
internal fun DevReviewList(state: ReviewState, settings: DevSettings) {
    var filter by remember { mutableStateOf(ListFilter()) }
    val shown = state.items.filter(filter::shows)
    Section(R.string.native_dev_review_recordings, "dev_review_list") {
        Body(stringResource(R.string.native_dev_review_plays_room), tag = "dev_review_plays_room")
        if (state.playBlocked) {
            Body(
                stringResource(R.string.native_dev_review_block_monitoring),
                tag = "dev_review_blocked",
                color = MaterialTheme.colorScheme.onSurface,
            )
        }
        RatedFilter(state.items, filter) { filter = it }
        GroupFilter(state.items, filter) { filter = it }
        if (shown.isEmpty() && !state.loading) {
            Body(
                stringResource(
                    if (state.items.isEmpty()) R.string.native_dev_review_empty
                    else R.string.native_dev_review_no_match
                ),
                tag = "dev_review_empty",
            )
        }
    }
    for (item in shown.take(filter.limit)) {
        key(item.base) {
            RecordingCard(item, state, settings) { label ->
                filter = filter.copy(kept = filter.kept + item.base)
                settings.label(item.base, label)
            }
        }
    }
    if (shown.size > filter.limit) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_dev_review_more, shown.size - filter.limit),
                "dev_review_more",
            ),
            { filter = filter.copy(limit = filter.limit + PAGE) },
        )
    }
}

@Composable
private fun RatedFilter(items: List<ReviewItem>, now: ListFilter, onChange: (ListFilter) -> Unit) {
    Body(stringResource(R.string.native_dev_review_filter_rating))
    Chips {
        for (r in Rated.entries) {
            CountChip(
                ControlLabel(stringResource(r.text), r.tag),
                items.count(r.matches),
                now.rated == r,
            ) {
                onChange(ListFilter(r, now.group))
            }
        }
    }
}

/** The classifier's groups that occur, so no chip leads to an empty list by itself. */
@Composable
private fun GroupFilter(items: List<ReviewItem>, now: ListFilter, onChange: (ListFilter) -> Unit) {
    Body(stringResource(R.string.native_dev_review_filter_group))
    Chips {
        CountChip(
            ControlLabel(
                stringResource(R.string.native_dev_review_filter_all),
                "dev_review_group_all",
            ),
            items.size,
            now.group == null,
        ) {
            onChange(ListFilter(now.rated))
        }
        for (g in SoundGroup.entries) {
            val n = items.count { it.group == g }
            if (n == 0) continue
            val tag = "dev_review_group_${g.name.lowercase()}"
            CountChip(ControlLabel(stringResource(g.text()), tag), n, now.group == g) {
                onChange(ListFilter(now.rated, g))
            }
        }
    }
}

@Composable
private fun CountChip(label: ControlLabel, count: Int, selected: Boolean, onClick: () -> Unit) {
    val text = stringResource(R.string.native_dev_review_filter_count, label.text, count)
    ChoiceChip(label.copy(text = text), selected, onClick)
}

@Composable
private fun Chips(content: @Composable () -> Unit) {
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        content()
    }
}

@Composable
private fun RecordingCard(
    item: ReviewItem,
    state: ReviewState,
    settings: DevSettings,
    onLabel: (ReviewLabel) -> Unit,
) {
    AppCard(Modifier.testTag("dev_review_item_${item.base}")) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            RecordingFacts(item, Modifier.weight(1f))
            PlayButton(item, state, settings)
        }
        Body(
            stringResource(
                if (item.label == null) R.string.native_dev_review_not_rated_yet
                else R.string.native_dev_review_your_rating
            ),
            tag = "dev_review_rating_${item.base}",
        )
        Chips {
            for (choice in LabelChoice.entries) {
                ChoiceChip(
                    ControlLabel(stringResource(choice.text), "${choice.tag}_${item.base}"),
                    item.label == choice.label,
                ) {
                    onLabel(choice.label)
                }
            }
        }
    }
}

@Composable
private fun RecordingFacts(item: ReviewItem, modifier: Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(
            formatDateTime(item.startMs),
            style = MaterialTheme.typography.titleMedium,
            color = MaterialTheme.colorScheme.onSurface,
        )
        Body(
            stringResource(R.string.native_dev_review_length, formatClock(item.lengthMs)),
            tag = "dev_review_length_${item.base}",
        )
        Body(
            stringResource(
                R.string.native_dev_review_sounds_like,
                stringResource(item.group.text()),
            )
        )
        Body(
            stringResource(
                if (item.alertSent) R.string.native_dev_review_item_alert
                else R.string.native_dev_review_item_no_alert
            )
        )
    }
}

@Composable
private fun PlayButton(item: ReviewItem, state: ReviewState, settings: DevSettings) {
    if (state.playing == item.base) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_dev_review_stop),
                "dev_review_stop_${item.base}",
            ),
            settings::stopPlayback,
        )
    } else {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_dev_review_play),
                "dev_review_play_${item.base}",
            ),
            { settings.play(item.base) },
            enabled = !state.playBlocked,
        )
    }
}

@Composable
private fun formatDateTime(wallMs: Long): String {
    val zone = LocalUiEnv.current.zone
    val locale = LocalConfiguration.current.locales[0]
    val format =
        remember(locale, zone) {
            DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT, locale).apply {
                timeZone = zone
            }
        }
    return format.format(Date(wallMs))
}

private fun SoundGroup.text(): Int =
    when (this) {
        SoundGroup.BABY_CHILD -> R.string.native_dev_review_group_child
        SoundGroup.ADULT_SPEECH -> R.string.native_dev_review_group_speech
        SoundGroup.MUSIC_TV -> R.string.native_dev_review_group_music
        SoundGroup.DOOR_KNOCK -> R.string.native_dev_review_group_door
        SoundGroup.OTHER -> R.string.native_dev_review_group_other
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
