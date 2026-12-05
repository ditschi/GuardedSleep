package org.guardedsleep.app.alerts

/**
 * Maps the core's volume step (0 to 4, `VOLUME_STEPS`) to the playback gain in percent. The core
 * decides the step, the platform only maps it. Stub: 5.2 red step.
 */
object AlertGain {
    fun pctForStep(step: Int): Int = 0
}
