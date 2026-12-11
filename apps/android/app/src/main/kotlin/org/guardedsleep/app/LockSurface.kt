package org.guardedsleep.app

import android.app.Activity

/**
 * Whether the monitor shows over the lock screen (`lock-screen-status`, design D4). A seam over
 * `setShowWhenLocked`, which Robolectric does not expose at runtime; tests assert on a fake.
 */
interface LockSurface {
    fun show(over: Boolean)

    /** Whether recents may keep a screenshot of the window (API 33+; older systems keep none). */
    fun recentsScreenshots(enabled: Boolean) {}
}

/** The real surface: `Activity.setShowWhenLocked` (API 27; the app's minSdk is 26). */
class WindowLockSurface(private val activity: Activity) : LockSurface {
    override fun show(over: Boolean) {
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.O_MR1) {
            activity.setShowWhenLocked(over)
        } else {
            val flag = android.view.WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED
            @Suppress("DEPRECATION")
            if (over) activity.window.addFlags(flag) else activity.window.clearFlags(flag)
        }
    }

    override fun recentsScreenshots(enabled: Boolean) {
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.TIRAMISU) {
            activity.setRecentsScreenshotEnabled(enabled)
        }
    }
}
