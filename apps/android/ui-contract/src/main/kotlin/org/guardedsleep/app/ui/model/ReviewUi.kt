package org.guardedsleep.app.ui.model

/** What the developer heard in a stored snippet (`sound-label-review`, debug builds only). */
enum class ReviewLabel {
    CHILD,
    NOT_CHILD,
    /** Stored apart from [CHILD]; the statistics count it as a child and show it separately. */
    UNSURE,
}

/**
 * Smallest number of labels a statistics line needs before it shows a percentage; below it only
 * counts are shown, because a rate from a handful of snippets would look like a result.
 */
const val REVIEW_MIN_FOR_PERCENT = 30

/** The classifier's groups; a snippet sits in the one with the highest score. */
enum class SoundGroup {
    BABY_CHILD,
    ADULT_SPEECH,
    MUSIC_TV,
    DOOR_KNOCK,
    OTHER,
}

/**
 * One recording in the review list. [startMs] is the loud period's start, [lengthMs] the length of
 * the stored audio (with its 2 s lead, so it can be longer than the loud period).
 */
data class ReviewItem(
    val base: String,
    val startMs: Long,
    val lengthMs: Long,
    val alertSent: Boolean,
    val group: SoundGroup,
    val label: ReviewLabel?,
)

/**
 * The review statistics. Counts only; the percentages are null below [REVIEW_MIN_FOR_PERCENT].
 * "Scored not child" means the shipping model's child score is under its validation cutoff.
 */
data class ReviewStats(
    /** Snippets with a stored recording (N of "n of N labelled"). */
    val snippets: Int = 0,
    val labelled: Int = 0,
    /** Entries labelled Child or Unsure (Unsure counted as Child). */
    val childLabelled: Int = 0,
    val unsureLabelled: Int = 0,
    /** Of [childLabelled], how many the cutoff would have scored not child. */
    val childScoredNotChild: Int = 0,
    /** Alerted entries labelled Not child. */
    val alertedNotChild: Int = 0,
    /** Of [alertedNotChild], how many the cutoff would have held back. */
    val heldBack: Int = 0,
    val alerts: Int = 0,
    val alertsScoredNotChild: Int = 0,
) {
    val childMissPercent: Int?
        get() = percent(childScoredNotChild, childLabelled)

    val heldBackPercent: Int?
        get() = percent(heldBack, alertedNotChild)

    private fun percent(part: Int, whole: Int): Int? =
        if (whole >= REVIEW_MIN_FOR_PERCENT) Math.round(100f * part / whole) else null
}

/** The review screen's state: the stats, every recording (newest first) and the one playing now. */
data class ReviewState(
    val stats: ReviewStats = ReviewStats(),
    val items: List<ReviewItem> = emptyList(),
    /** True until the stored entries have been read once. */
    val loading: Boolean = false,
    val playing: String? = null,
    /** True while monitoring runs: playing is refused. */
    val playBlocked: Boolean = false,
)
