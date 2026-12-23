package org.guardedsleep.app.ui.common

import android.view.Window
import android.view.WindowManager
import java.util.WeakHashMap
import org.guardedsleep.app.ui.model.InviteUi

/**
 * The one owner of `FLAG_SECURE` on a window. Each reason (pairing code, over the keyguard, the
 * developer review) holds the flag on its own; the flag is on while any reason is held, so one
 * reason ending can never clear it for another. Main thread only.
 */
object SecureWindow {
    private val reasons = WeakHashMap<Window, MutableSet<String>>()

    fun hold(window: Window, reason: String) {
        reasons.getOrPut(window) { mutableSetOf() }.add(reason)
        apply(window)
    }

    fun release(window: Window, reason: String) {
        reasons[window]?.remove(reason)
        apply(window)
    }

    /** Sets a reason on or off in one call, for flows that compute a boolean. */
    fun set(window: Window, reason: String, on: Boolean) =
        if (on) hold(window, reason) else release(window, reason)

    /** The reason of the baby unit's own invite: its code and its question are secrets. */
    const val BABY_INVITE = "baby-invite"

    /** The window is secure while the baby unit's code or the question about a device is up. */
    fun forBabyInvite(window: Window, invite: InviteUi?) =
        set(window, BABY_INVITE, invite is InviteUi.Showing || invite is InviteUi.Joined)

    private fun apply(window: Window) {
        if (reasons[window].isNullOrEmpty()) {
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }
}
