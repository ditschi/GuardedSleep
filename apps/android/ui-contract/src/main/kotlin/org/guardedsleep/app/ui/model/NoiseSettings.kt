package org.guardedsleep.app.ui.model

/** The hold and audio tail choices of the Settings list (`audio-monitoring` "Audio tail"). */
object NoiseChoices {
    val HOLD_SECONDS: List<Int> = listOf(1, 2, 3, 5, 10, 15)
    val TAIL_SECONDS: List<Int> = listOf(2, 5, 10, 15, 30, 60)
    const val DEFAULT_TAIL_SECONDS = 15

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
    val tailChoices: List<Int>?,
    val tailSelected: Int?,
)

/** The noise settings of [role]'s Settings list for [s]; the tail is the baby's alone. */
/**
 * The choice nearest to [seconds] (a tie goes to the shorter hold); the exact value stays stored.
 */
internal fun nearestHoldChoice(seconds: Int): Int =
    NoiseChoices.HOLD_SECONDS.minWith(compareBy<Int> { Math.abs(it - seconds) }.thenBy { it })

fun noiseSettingsView(role: Role, s: SettingsState): NoiseSettingsView =
    NoiseSettingsView(
        holdChoices = NoiseChoices.HOLD_SECONDS,
        holdSelected = nearestHoldChoice(s.holdSeconds),
        moreAlertsHint = s.holdSeconds <= NoiseChoices.HINT_HOLD_SECONDS,
        tailChoices = if (role == Role.BABY) NoiseChoices.TAIL_SECONDS else null,
        tailSelected = if (role == Role.BABY) s.audioTailSeconds else null,
    )

/** A value pair of a parent's link: a linear RMS threshold and a hold in whole seconds. */
data class GateValuesUi(val threshold: Float, val holdSeconds: Int) {
    companion object {
        /** From the core's units: a linear RMS threshold and a hold in milliseconds. */
        fun of(threshold: Double, holdMs: Long) =
            GateValuesUi(threshold.toFloat(), (holdMs / 1000L).toInt())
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
fun wholeDbfsOf(threshold: Float): Int =
    Math.round(20.0 * Math.log10(threshold.toDouble().coerceAtLeast(1e-9))).toInt()
