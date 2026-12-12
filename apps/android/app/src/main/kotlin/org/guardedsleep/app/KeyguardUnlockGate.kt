package org.guardedsleep.app

import android.app.Activity
import android.app.KeyguardManager
import android.os.PowerManager
import org.guardedsleep.app.ui.common.ManageAccess
import org.guardedsleep.app.ui.common.ManageGate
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

/**
 * The call-time gate of "Manage places" (`parent-manager-role`): a secure screen lock must exist,
 * the screen must be on and the keyguard gone. Locked or off asks the system to unlock and runs
 * nothing afterwards, the user taps again; a missing service fails closed.
 */
class KeyguardManageGate(
    private val activity: Activity,
    private val dismisser: KeyguardDismisser = ActivityKeyguardDismisser(activity),
) : ManageGate {
    override fun check(): ManageAccess {
        val keyguard =
            activity.getSystemService(KeyguardManager::class.java)
                ?: return ManageAccess.NEEDS_UNLOCK
        if (!keyguard.isDeviceSecure) return ManageAccess.NO_SECURE_LOCK
        val on = activity.getSystemService(PowerManager::class.java)?.isInteractive == true
        if (on && !keyguard.isKeyguardLocked) return ManageAccess.ALLOWED
        dismisser.dismiss {}
        return ManageAccess.NEEDS_UNLOCK
    }
}

/**
 * The lock port of "Invite a parent device" (`parent-invites-parent`, design D5). It asks the
 * system at every call; a missing service is [org.guardedsleep.app.link.InviteLock.UNKNOWN], which
 * fails closed. The unlock request goes to the resumed activity, if any, and nothing waits for it.
 */
class KeyguardInviteGate(
    private val context: android.content.Context,
    private val unlock: () -> Unit,
) : org.guardedsleep.app.link.InviteGate {
    override fun lock(): org.guardedsleep.app.link.InviteLock {
        val keyguard =
            context.getSystemService(KeyguardManager::class.java)
                ?: return org.guardedsleep.app.link.InviteLock.UNKNOWN
        if (!keyguard.isDeviceSecure) return org.guardedsleep.app.link.InviteLock.NO_SECURE_LOCK
        val on =
            context.getSystemService(PowerManager::class.java)?.isInteractive
                ?: return org.guardedsleep.app.link.InviteLock.UNKNOWN
        return if (on && !keyguard.isKeyguardLocked) org.guardedsleep.app.link.InviteLock.UNLOCKED
        else org.guardedsleep.app.link.InviteLock.KEYGUARD
    }

    override fun requestUnlock() = unlock()
}
