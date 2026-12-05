package org.guardedsleep.app.alerts

import android.content.Context

/**
 * The screen wake lock of one noise alert (`parent-alerts` "Alert sequence"): held at normal
 * brightness from the alert start to its end or the pause. Stub: 5.2 red step, no lock yet.
 */
class AlertWakeLock(@Suppress("UNUSED_PARAMETER") context: Context) {
    fun acquire() = Unit

    fun release() = Unit
}
