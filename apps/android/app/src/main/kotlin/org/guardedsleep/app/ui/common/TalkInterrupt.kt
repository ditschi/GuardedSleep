package org.guardedsleep.app.ui.common

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext

/**
 * Ends a talk when the app leaves the foreground, the screen turns off or a call starts
 * (`talk-back` "Talk ends when the hold is interrupted"). Touch cancellation ends it in the button
 * itself.
 */
@Composable
fun TalkInterruptEffect(onInterrupt: () -> Unit) {
    val ctx = LocalContext.current
    val owner = androidx.lifecycle.compose.LocalLifecycleOwner.current
    val interrupt = rememberUpdatedState(onInterrupt)
    androidx.compose.runtime.DisposableEffect(owner, ctx) {
        val observer =
            androidx.lifecycle.LifecycleEventObserver { _, e ->
                if (e == androidx.lifecycle.Lifecycle.Event.ON_STOP) interrupt.value()
            }
        owner.lifecycle.addObserver(observer)
        val off =
            object : android.content.BroadcastReceiver() {
                override fun onReceive(c: android.content.Context?, i: android.content.Intent?) =
                    interrupt.value()
            }
        androidx.core.content.ContextCompat.registerReceiver(
            ctx,
            off,
            android.content.IntentFilter(android.content.Intent.ACTION_SCREEN_OFF),
            androidx.core.content.ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        val stopCallWatch: () -> Unit =
            if (android.os.Build.VERSION.SDK_INT >= 31) watchCalls(ctx) { interrupt.value() }
            else {
                // Before Android 12 the call screen takes the foreground, so `onStop` covers it.
                {}
            }
        onDispose {
            owner.lifecycle.removeObserver(observer)
            runCatching { ctx.unregisterReceiver(off) }
            stopCallWatch()
        }
    }
}

/** A call (or a ringing phone) changes the audio mode; returns the function that stops watching. */
@androidx.annotation.RequiresApi(31)
private fun watchCalls(ctx: android.content.Context, onCall: () -> Unit): () -> Unit {
    val am = ctx.getSystemService(android.media.AudioManager::class.java) ?: return {}
    // Inside the API 31 function: MODE_CALL_SCREENING needs API 30, a top-level set fails Lint.
    val callModes =
        setOf(
            android.media.AudioManager.MODE_IN_CALL,
            android.media.AudioManager.MODE_RINGTONE,
            android.media.AudioManager.MODE_CALL_SCREENING,
        )
    val listener =
        android.media.AudioManager.OnModeChangedListener { m ->
            if (m in callModes) onCall()
        }
    am.addOnModeChangedListener(androidx.core.content.ContextCompat.getMainExecutor(ctx), listener)
    return { am.removeOnModeChangedListener(listener) }
}
