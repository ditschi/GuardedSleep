package org.guardedsleep.app.alerts

import android.os.Handler

/**
 * Blinks the [ScreenFlash] at 1 Hz (500 ms lit, 500 ms dark, well under the 3 Hz photosensitivity
 * limit) while any alert wants it and the parent turned the option on. Runs on the main looper.
 */
internal class FlashDriver(
    private val flash: ScreenFlash,
    private val enabled: () -> Boolean,
    private val handler: Handler,
) {
    /** A noise alert runs. */
    var noise = false

    /** The level 3 connection alarm sounds. */
    var link = false

    private var fault = false
    private var lit = false
    private var loop: Runnable? = null
    private val endFault = Runnable {
        fault = false
        update()
    }

    /** A one-shot fault (critical battery, stopped baby unit) flashes for [FAULT_FLASH_MS]. */
    fun faultOnce() {
        fault = true
        handler.removeCallbacks(endFault)
        handler.postDelayed(endFault, FAULT_FLASH_MS)
        update()
    }

    private val wanted: Boolean
        get() = noise || link || fault

    fun update() {
        if (enabled() && wanted) start() else stop()
    }

    fun clear() {
        noise = false
        link = false
        fault = false
        handler.removeCallbacks(endFault)
        stop()
    }

    private fun start() {
        if (loop != null) return
        val r =
            object : Runnable {
                override fun run() {
                    lit = !lit
                    flash.set(lit)
                    handler.postDelayed(this, HALF_PERIOD_MS)
                }
            }
        loop = r
        r.run()
    }

    private fun stop() {
        val r = loop ?: return
        handler.removeCallbacks(r)
        loop = null
        lit = false
        flash.set(false)
    }

    private companion object {
        const val HALF_PERIOD_MS = 500L
        const val FAULT_FLASH_MS = 30_000L
    }
}
