package org.guardedsleep.app.ui.model

/**
 * The baby sensitivity slider in decibels (`alpha-field-test-feedback` design §3). The core keeps a
 * linear threshold; the slider moves in even steps of loudness. A position `p` is 0 (least
 * sensitive) to 1 (most sensitive): `dBFS = -55 + 40 * (1 - p)`, threshold `10^(dBFS / 20)`. The
 * lowest threshold the core accepts is its own constant (`min_noise_threshold()`, applied by the
 * platform layer); [MOST_SENSITIVE_DBFS] stays above it, so no slider position is ever refused.
 */
object Sensitivity {
    const val MOST_SENSITIVE_DBFS = -55.0
    const val SPAN_DB = 40.0

    /** Provisional default, tuned on the reference phone in task 7.1: -36 dBFS. */
    const val DEFAULT_THRESHOLD = 0.016f

    /**
     * The level meter shows this range, so the threshold tick and the bar share the slider scale.
     */
    private const val METER_FLOOR_DBFS = -60.0
    private const val METER_CEIL_DBFS = -10.0

    fun dbfsOf(position: Float): Double =
        MOST_SENSITIVE_DBFS + SPAN_DB * (1.0 - position.coerceIn(0f, 1f))

    fun thresholdOf(position: Float): Float = Math.pow(10.0, dbfsOf(position) / 20.0).toFloat()

    /** A linear RMS level in dBFS; silence is floored at -180 dBFS instead of minus infinity. */
    internal fun dbfsOfLevel(level: Float): Double =
        20.0 * Math.log10(level.toDouble().coerceAtLeast(1e-9))

    /** The slider position for a stored threshold; a value outside the range is clamped. */
    fun positionOf(threshold: Float): Float {
        val db = dbfsOfLevel(threshold)
        return (1.0 - (db - MOST_SENSITIVE_DBFS) / SPAN_DB).coerceIn(0.0, 1.0).toFloat()
    }

    /** A level (0..1 RMS) as a fraction of the meter bar, on the same decibel scale. */
    fun meterFraction(level: Float): Float {
        val db = dbfsOfLevel(level)
        return ((db - METER_FLOOR_DBFS) / (METER_CEIL_DBFS - METER_FLOOR_DBFS))
            .coerceIn(0.0, 1.0)
            .toFloat()
    }
}
