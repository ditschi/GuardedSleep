package org.guardedsleep.app.devsound

import org.guardedsleep.app.ui.model.ReviewItem
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewStats
import org.guardedsleep.app.ui.model.SoundGroup

/**
 * The shipping model's validation cutoff on the child group score (`spike-sound-classification`).
 */
const val CHILD_CUTOFF = 4.7e-4

const val CHILD_GROUP = "baby_child"

/** What the review reads from one stored entry; the entry itself stays in the store. */
data class ReviewRecord(
    val base: String,
    val startMs: Long,
    val alertSent: Boolean,
    val childScore: Double,
    val group: SoundGroup,
    val hasSnippet: Boolean,
    val label: ReviewLabel?,
    val lengthMs: Long = 0L,
) {
    val scoredNotChild: Boolean
        get() = childScore < CHILD_CUTOFF
}

fun reviewRecords(items: List<StoredItem>): List<ReviewRecord> = items.mapNotNull { item ->
    val e = item.entry
    val scores = e.optJSONObject("groupScores") ?: return@mapNotNull null
    val top = scores.keys().asSequence().maxByOrNull { scores.optDouble(it, 0.0) } ?: ""
    ReviewRecord(
        base = item.base,
        startMs = e.optLong("startMs"),
        alertSent = e.optBoolean("noiseEventSent"),
        childScore = scores.optDouble(CHILD_GROUP, 0.0),
        group = groupOf(top),
        hasSnippet = e.has("snippetFile"),
        label = labelOf(e.optString("label")),
        lengthMs = item.snippetMs,
    )
}

/** Every recording, labelled or not, newest first. */
fun reviewItems(records: List<ReviewRecord>): List<ReviewItem> =
    records
        .filter { it.hasSnippet }
        .sortedByDescending { it.base }
        .map { ReviewItem(it.base, it.startMs, it.lengthMs, it.alertSent, it.group, it.label) }

fun reviewStats(records: List<ReviewRecord>): ReviewStats {
    val snip = records.filter { it.hasSnippet }
    val labelled = snip.filter { it.label != null }
    val child = labelled.filter { it.label != ReviewLabel.NOT_CHILD }
    val notChildAlerted = labelled.filter { it.label == ReviewLabel.NOT_CHILD && it.alertSent }
    val alerts = snip.filter { it.alertSent }
    return ReviewStats(
        snippets = snip.size,
        labelled = labelled.size,
        childLabelled = child.size,
        unsureLabelled = labelled.count { it.label == ReviewLabel.UNSURE },
        childScoredNotChild = child.count { it.scoredNotChild },
        alertedNotChild = notChildAlerted.size,
        heldBack = notChildAlerted.count { it.scoredNotChild },
        alerts = alerts.size,
        alertsScoredNotChild = alerts.count { it.scoredNotChild },
    )
}

internal fun labelName(label: ReviewLabel): String =
    when (label) {
        ReviewLabel.CHILD -> "child"
        ReviewLabel.NOT_CHILD -> "notChild"
        ReviewLabel.UNSURE -> "unsure"
    }

private fun labelOf(name: String): ReviewLabel? =
    ReviewLabel.entries.firstOrNull { labelName(it) == name }

private fun groupOf(name: String): SoundGroup =
    when (name) {
        CHILD_GROUP -> SoundGroup.BABY_CHILD
        "adult_speech" -> SoundGroup.ADULT_SPEECH
        "music_tv" -> SoundGroup.MUSIC_TV
        "door_knock" -> SoundGroup.DOOR_KNOCK
        else -> SoundGroup.OTHER
    }
