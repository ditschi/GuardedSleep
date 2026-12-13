package org.guardedsleep.app.ui.model

/**
 * The parent's "Sensitivity" control on the monitoring screen (`parent-adjusts-sensitivity`, slice
 * 11). Red-step stubs: nothing fills them yet.
 */
enum class SensitivityButtonUi {
    /** Not connected (or not monitoring): no button, nothing is sent or queued. */
    HIDDEN,
    ENABLED,

    /** The baby has not pinned this parent: "Reconnect once with this baby device ...". */
    DISABLED_NEEDS_RECONNECT,
}

/** Where this parent's own request stands (the core's `GateRequestState`). */
enum class GateRequestUi {
    PENDING,
    APPLIED,
    FAILED,
}

/** The other parent's gate against this one's, never values (the core's `GateRelation`). */
enum class GateRelationUi {
    MORE_SENSITIVE,
    SAME,
    LESS_SENSITIVE,
}

/** The warning chip of a risky value: above -30 dBFS, or a hold above 10 s. */
enum class GateWarningUi {
    NONE,
    ALERTS_LATE,
    MAY_NOT_HEAR_QUIET_CRYING,
}

data class SensitivityUi(
    val button: SensitivityButtonUi = SensitivityButtonUi.HIDDEN,
    val request: GateRequestUi? = null,
    /** The last request came less than 1 s after the one before and was not sent. */
    val tooSoon: Boolean = false,
    /** The values of this link's last status; null before the baby reported any. */
    val values: GateValuesUi? = null,
    /** The warning of [values], shown whenever the control is closed, also after a restart. */
    val warning: GateWarningUi = GateWarningUi.NONE,
    /** The other connected parent's relation; null with one parent. */
    val relation: GateRelationUi? = null,
    /** The control states that this device alerts at its own setting (two parents connected). */
    val ownSettingStatement: Boolean = false,
    /** "Undo" is offered (the core's `NoiseGateUndo { available }`). */
    val undoAvailable: Boolean = false,
)
