package org.guardedsleep.app.alerts

import android.content.Context
import android.os.PowerManager

/**
 * The CPU wake lock of one noise alert: it keeps the warning tone and the child's audio running
 * while the full-screen activity starts. The screen itself stays on through the activity window
 * flag (`AlertActivity`), not through this lock (the screen wake lock levels are deprecated). The
 * timeout is only a safety net; the lock is released when the alert ends, on a pause and in
 * `AlertController.clear`.
 */
class AlertWakeLock(context: Context) {
    private val lock =
        context
            .getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, TAG)
            .apply { setReferenceCounted(false) }

    /** Takes the lock, or renews its safety timeout while it is held. */
    fun acquire() = lock.acquire(SAFETY_TIMEOUT_MS)

    fun release() {
        if (lock.isHeld) lock.release()
    }

    private companion object {
        const val TAG = "guardedsleep:alert"
        const val SAFETY_TIMEOUT_MS = 10 * 60 * 1000L
    }
}
