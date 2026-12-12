package org.guardedsleep.app

import android.app.Activity
import android.app.KeyguardManager
import org.guardedsleep.app.ui.common.UnlockGate

/** Asks the system to unlock the phone; [onSuccess] runs after a success only (design D3). */
fun interface KeyguardDismisser {
    fun dismiss(onSuccess: () -> Unit)
}

/**
 * The real dismisser: `KeyguardManager.requestDismissKeyguard` (API 26); a cancel drops the action.
 */
class ActivityKeyguardDismisser(private val activity: Activity) : KeyguardDismisser {
    override fun dismiss(onSuccess: () -> Unit) {
        val keyguard = activity.getSystemService(KeyguardManager::class.java) ?: return
        keyguard.requestDismissKeyguard(
            activity,
            object : KeyguardManager.KeyguardDismissCallback() {
                override fun onDismissSucceeded() = onSuccess()
            },
        )
    }
}

/**
 * The unlock gate of the monitor over the lock screen (`lock-screen-status`, design D3). It asks
 * `KeyguardManager` at every call instead of trusting a cached state; a missing service counts as
 * locked (fail closed).
 */
class KeyguardUnlockGate(
    private val activity: Activity,
    private val dismisser: KeyguardDismisser = ActivityKeyguardDismisser(activity),
) : UnlockGate {
    override fun request(action: () -> Unit) {
        val locked =
            activity.getSystemService(KeyguardManager::class.java)?.isKeyguardLocked ?: true
        if (locked) dismisser.dismiss(action) else action()
    }
}
