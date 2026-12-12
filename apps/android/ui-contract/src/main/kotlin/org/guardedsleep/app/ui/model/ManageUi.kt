package org.guardedsleep.app.ui.model

/**
 * What the parent monitor offers for "Manage places" (`parent-manager-role`): nothing, the screen,
 * or the hint that the baby unit is too old to know it. No timer guesses between the last two.
 */
enum class ManageEntryUi {
    HIDDEN,
    AVAILABLE,
    NEEDS_UPDATE,
}

/**
 * One saved parent device of the baby unit, as its device name and flags (never a connection name).
 */
data class ManagePlaceUi(
    /** The baby unit's id of this place for the running session; what a removal names. */
    val id: Long,
    /** The name the parent device sent itself; empty when it sent none. */
    val name: String,
    /** The 1-based position in the list, for the fallback name "Parent device 3". */
    val position: Int,
    val connected: Boolean,
    val manager: Boolean,
    /** This device. */
    val you: Boolean,
    /** The baby unit would accept a removal right now. */
    val removable: Boolean,
)

/** The baby unit's plain reply to the last removal. */
enum class ManageAnswerUi {
    REMOVED,
    ONLY_BABY_DEVICE,
    NO_MORE_CHANGES,
}

/** The list the baby unit sent a manager, and its last answer. */
data class ManagePlacesUi(
    val places: List<ManagePlaceUi> = emptyList(),
    /** Parent devices connected right now. */
    val connected: Int = 0,
    /** Manage changes the baby unit still allows tonight. */
    val changesLeft: Int = 3,
    val answer: ManageAnswerUi? = null,
    /** The most saved parent devices a baby unit lists. */
    val capacity: Int = 10,
)
