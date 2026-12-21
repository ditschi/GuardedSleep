package org.guardedsleep.app.ui.model

/** The two child states (`parent-alerts` "With the child"): going for a visit, or staying. */
enum class ChildModeUi {
    VISIT,
    STAY,
}

/**
 * This device holds the child state. [untilWallMs] is when the next question comes (wall clock);
 * null while staying, which shows no time. [nobodyElse] is set when no other parent device is
 * connected, so nobody else is alerted.
 */
data class ChildStateUi(
    val mode: ChildModeUi,
    val untilWallMs: Long? = null,
    val nobodyElse: Boolean = false,
)

/**
 * The question "Still with the child?" is open on this device; [loudChild] marks the loud-child
 * rule (a stay only), [otherName] names the other parent device when it keeps alerting.
 */
data class ChildQuestionUi(val loudChild: Boolean = false, val otherName: String? = null)

/** What this device's own start or end answered; it stays until the next start. */
sealed interface ChildNoteUi {
    /** The start was not delivered: the other parent's device keeps alerting. */
    data class NotReached(val otherName: String?) : ChildNoteUi

    /** The question was not answered: alerts are on again. */
    data object Unconfirmed : ChildNoteUi
}

/**
 * The other parent device holds a child state: this device is silent for noise. [name] is null when
 * the baby unit holds no name (the UI shows the default copy); [untilWallMs] is null while staying.
 */
data class OtherChildStateUi(
    val mode: ChildModeUi,
    val name: String? = null,
    val sinceWallMs: Long = 0L,
    val untilWallMs: Long? = null,
)

/** Why the other parent device's state ended, for the one line that replaces it. */
enum class OtherChildEndUi {
    ENDED,
    UNCONFIRMED,
    LOST,
}

data class OtherChildEndUiNote(val end: OtherChildEndUi, val name: String? = null)
