package org.guardedsleep.app.link

/**
 * The one current [Run] of the controller and the counter that numbers runs. Core-thread callbacks
 * and the UI thread both read and swap it, so every change goes through this class's lock; callers
 * never synchronize on the controller for the run.
 */
internal class RunSlot {
    @Volatile
    var current: Run? = null
        private set

    private var counter = 0

    /** The next run id (also used by pending hub links, which share the numbering). */
    @Synchronized fun nextId(): Int = ++counter

    /** Makes [r] the current run. */
    @Synchronized
    fun set(r: Run) {
        current = r
    }

    /** Empties the slot and returns the run it held, or null. */
    @Synchronized fun swapOut(): Run? = current.also { current = null }

    /** Empties the slot only if [r] is still the current run; true when it was. */
    @Synchronized
    fun takeIfCurrent(r: Run): Boolean = (current === r).also { if (it) current = null }
}
