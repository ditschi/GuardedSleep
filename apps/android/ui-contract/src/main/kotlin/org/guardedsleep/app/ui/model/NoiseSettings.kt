package org.guardedsleep.app.ui.model

/** The hold and audio tail choices of the Settings list (`audio-monitoring` "Audio tail"). */
object NoiseChoices {
    val HOLD_SECONDS: List<Int> = listOf(1, 2, 3, 5, 10, 15)
    val TAIL_SECONDS: List<Int> = listOf(2, 5, 10, 15, 30, 60)
    const val DEFAULT_TAIL_SECONDS = 15

    /** The loud-time window choices (`alarm-on-intermittent-crying`); the same list as the web. */
    val WINDOW_SECONDS: List<Int> = listOf(10, 20, 30, 45, 60)

    /** The window of a stored setting that has none (and of a fresh baby unit). */
    const val DEFAULT_WINDOW_SECONDS = 20

    /** The tail the core accepts at least; a stored smaller value is raised to it. */
    const val MIN_TAIL_SECONDS = 2

    /** The tail the core accepts at most. */
    const val MAX_TAIL_SECONDS = 60

    /** The tail choice shown as "short". */
    const val SHORT_TAIL_SECONDS = 2

    /** The hold at or below which the "more alerts" hint shows (a hint only, never a block). */
    const val HINT_HOLD_SECONDS = 1

    /** Where the parent's Sensitivity control starts before the baby reported any values. */
    val START_THRESHOLD: Float = Sensitivity.thresholdOf(0.5f)
    const val START_HOLD_SECONDS = 5
}

/** What the noise part of the Settings list shows; [tailChoices] is null where no tail is shown. */
data class NoiseSettingsView(
    val holdChoices: List<Int>,
    val holdSelected: Int,
    val moreAlertsHint: Boolean,
    /** Null on the parent: its window row is in the Sensitivity control. */
    val windowChoices: List<Int>?,
    val windowSelected: Int?,
    val tailChoices: List<Int>?,
    val tailSelected: Int?,
)

/**
 * The choice nearest to [seconds] (a tie goes to the shorter hold); the exact value stays stored.
 */
internal fun nearestHoldChoice(seconds: Int): Int =
    NoiseChoices.HOLD_SECONDS.minWith(compareBy<Int> { Math.abs(it - seconds) }.thenBy { it })

/**
 * The window choices a hold allows: at least twice the hold (the core's rule, shown as a limit).
 */
fun windowChoicesFor(holdSeconds: Int): List<Int> =
    NoiseChoices.WINDOW_SECONDS.filter { it >= holdSeconds * 2 }

/** The window that holds for [s]: a hold alone raises a too-small window, never lowers it. */
fun effectiveWindowSeconds(s: SettingsState): Int = maxOf(s.windowSeconds, s.holdSeconds * 2)

/** The noise settings of [role]'s Settings list for [s]; the tail is the baby's alone. */
fun noiseSettingsView(role: Role, s: SettingsState): NoiseSettingsView =
    NoiseSettingsView(
        holdChoices = NoiseChoices.HOLD_SECONDS,
        holdSelected = nearestHoldChoice(s.holdSeconds),
        moreAlertsHint = s.holdSeconds <= NoiseChoices.HINT_HOLD_SECONDS,
        windowChoices = if (role == Role.BABY) windowChoicesFor(s.holdSeconds) else null,
        windowSelected = if (role == Role.BABY) effectiveWindowSeconds(s) else null,
        tailChoices = if (role == Role.BABY) NoiseChoices.TAIL_SECONDS else null,
        tailSelected = if (role == Role.BABY) s.audioTailSeconds else null,
    )

/**
 * A value pair of a parent's link: a linear RMS threshold and a hold in whole seconds, plus the
 * window of the loud-time rule; [windowSeconds] is null while the baby reports none (an old baby).
 */
data class GateValuesUi(
    val threshold: Float,
    val holdSeconds: Int,
    val windowSeconds: Int? = null,
) {
    companion object {
        /** From the core's units: a linear RMS threshold, a hold and a window in milliseconds. */
        fun of(threshold: Double, holdMs: Long, windowMs: Long? = null) =
            GateValuesUi(
                threshold.toFloat(),
                (holdMs / 1000L).toInt(),
                windowMs?.let { (it / 1000L).toInt() },
            )
    }
}

/**
 * One parent that deviates from the baby's default, by its connection name. [changedFrom] is the
 * one line "Changed from the parent device: {old} -> {new}" until the baby's controls are touched;
 * [ownSetting] is the persistent chip, [risky] the risky chip (`SafetyColors`).
 */
data class ParentGateUi(
    val id: ConnectionId,
    val name: String,
    val values: GateValuesUi,
    val changedFrom: Pair<GateValuesUi, GateValuesUi>? = null,
    val ownSetting: Boolean = false,
    val risky: Boolean = false,
)

/** A linear threshold in whole dBFS, as the gate board shows it. */
fun wholeDbfsOf(threshold: Float): Int = Math.round(Sensitivity.dbfsOfLevel(threshold)).toInt()
