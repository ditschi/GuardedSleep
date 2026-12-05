package org.guardedsleep.app.alerts

/**
 * Maps the core's volume step (0 to 4, `VOLUME_STEPS`) to the playback gain in percent. The core
 * decides the step, the platform only maps it: step 0 is audible in a quiet bedroom, every step is
 * louder, step 4 is the maximum (`parent-alerts` "Alert volume steps").
 */
object AlertGain {
    private val PCT = intArrayOf(30, 45, 60, 80, 100)

    fun pctForStep(step: Int): Int = PCT[step.coerceIn(0, PCT.lastIndex)]
}
