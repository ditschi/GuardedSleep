package org.guardedsleep.app.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue

/**
 * True while the activity shows over the lock screen; the name accessors then return neutral copy
 * (`lock-screen-status`, design D2 and D5). Defaults to false; the activities provide it.
 */
val LocalOverKeyguard = compositionLocalOf { false }

/**
 * The unlock gate of the monitor and the kiosk over the lock screen (`lock-screen-status`, design
 * D3): [request] runs the action at once when the phone is unlocked, else asks the system to unlock
 * and runs it only after a success; a cancel drops it.
 */
fun interface UnlockGate {
    fun request(action: () -> Unit)
}

/**
 * The gate the activities provide; the default runs every action at once (previews, the alert
 * screen, tests that need no gate).
 */
val LocalUnlockGate = compositionLocalOf { UnlockGate { it() } }

/** Wraps [action] so it passes the [LocalUnlockGate]. */
@Composable
fun gated(action: () -> Unit): () -> Unit {
    val gate = LocalUnlockGate.current
    return { gate.request(action) }
}

/**
 * The parent-monitor controls that work without an unlock (design D3): Pause, End pause, its Undo
 * and the talk button. Every other control passes the gate; a new control is gated by default.
 */
private val WithoutUnlock =
    setOf(
        "alert_pause_button",
        "pause_end_button",
        "pause_undo_button",
        "parent_talk",
        "parent_talk_stop",
    )

/**
 * [gated] for the control tagged [tag], except the ones that need no unlock. The `manage_` controls
 * run their own call-time [ManageGate] and never wait for an unlock (`parent-manager-role`).
 */
@Composable
fun gatedFor(tag: String, action: () -> Unit): () -> Unit {
    val gate = LocalUnlockGate.current
    val own = tag in WithoutUnlock || tag.startsWith("manage_")
    return if (own) action else ({ gate.request(action) })
}

/**
 * Runs [onTrue] on the false-to-true edge of [LocalOverKeyguard] (sheets, dialogs and overlays
 * close when the screen falls back under the lock screen).
 */
@Composable
fun OnOverKeyguard(onTrue: () -> Unit) {
    val over = LocalOverKeyguard.current
    val current = rememberUpdatedState(onTrue)
    var was by remember { mutableStateOf(over) }
    LaunchedEffect(over) {
        if (over && !was) current.value()
        was = over
    }
}

/**
 * What the manage gate found at call time (`parent-manager-role` "Managing places needs an unlocked
 * device").
 */
enum class ManageAccess {
    ALLOWED,

    /** Locked or screen off: the system was asked to unlock, nothing else happens. */
    NEEDS_UNLOCK,

    /** The device has no secure screen lock. */
    NO_SECURE_LOCK,
}

/**
 * The call-time check of "Manage places": unlike [UnlockGate] it never runs the action after an
 * unlock; the user taps again. It fails closed.
 */
fun interface ManageGate {
    fun check(): ManageAccess
}

/** The gate the activity provides; the default allows (previews, tests that need no gate). */
val LocalManageGate = compositionLocalOf { ManageGate { ManageAccess.ALLOWED } }
