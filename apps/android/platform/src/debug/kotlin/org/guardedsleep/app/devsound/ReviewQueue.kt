package org.guardedsleep.app.devsound

import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewStats

/** The shipping model's validation cutoff on the child group score (`spike-sound-classification`). */
const val CHILD_CUTOFF = 4.7e-4

const val CHILD_GROUP = "baby_child"

/** Every n-th clear entry joins the queue as a control, so the stats see more than the alerts. */
private const val CONTROL_EVERY = 5

/** What the review reads from one stored entry; the entry itself stays in the store. */
data class ReviewRecord(
    val base: String,
    val startMs: Long,
    val alertSent: Boolean,
    val childScore: Double,
    val topGroup: String,
    val hasSnippet: Boolean,
    val label: ReviewLabel?,
    val labelledAtMs: Long,
    val durationMs: Long = 0L,
) {
    /** The model said "not a child" although an alert went out: the cases worth a listen. */
    val unclear: Boolean
        get() = alertSent && topGroup != CHILD_GROUP

    val scoredNotChild: Boolean
        get() = childScore < CHILD_CUTOFF
}

fun reviewRecords(items: List<StoredItem>): List<ReviewRecord> =
    items.mapNotNull { item ->
        val e = item.entry
        val scores = e.optJSONObject("groupScores") ?: return@mapNotNull null
        val top = scores.keys().asSequence().maxByOrNull { scores.optDouble(it, 0.0) } ?: ""
        ReviewRecord(
            base = item.base,
            startMs = e.optLong("startMs"),
            alertSent = e.optBoolean("noiseEventSent"),
            childScore = scores.optDouble(CHILD_GROUP, 0.0),
            topGroup = top,
            hasSnippet = e.has("snippetFile"),
            label = labelOf(e.optString("label")),
            labelledAtMs = e.optLong("labelledAtMs"),
            durationMs = e.optLong("durationMs"),
        )
    }

/**
 * Unlabelled snippets: unclear ones first (newest first), then every 5th clear snippet, counted
 * oldest first over all clear snippets including labelled ones, so a label never moves a position.
 */
fun reviewQueue(records: List<ReviewRecord>): List<ReviewRecord> {
    val withSnippet = records.filter { it.hasSnippet }.sortedBy { it.base }
    val unclear = withSnippet.filter { it.unclear && it.label == null }.asReversed()
    val controls =
        withSnippet
            .filterNot { it.unclear }
            .filterIndexed { i, _ -> (i + 1) % CONTROL_EVERY == 0 }
            .filter { it.label == null }
            .asReversed()
    return unclear + controls
}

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

private fun labelOf(name: String): ReviewLabel? = ReviewLabel.entries.firstOrNull { labelName(it) == name }
