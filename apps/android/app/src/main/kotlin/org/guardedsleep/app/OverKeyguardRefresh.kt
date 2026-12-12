package org.guardedsleep.app

import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.ContextCompat

/**
 * The cached "over the keyguard" state of an activity (design D2). Starts true (fail closed);
 * `ACTION_SCREEN_OFF` closes it, `ACTION_USER_PRESENT` opens it, and [refreshFrom] re-reads the
 * keyguard at start, resume and window focus. Compose state so the UI follows it.
 */
class OverKeyguardRefresh {
    var value: Boolean by mutableStateOf(true)
        private set

    /** Feeds a system broadcast action (`ACTION_SCREEN_OFF`, `ACTION_USER_PRESENT`). */
    fun onAction(action: String) {
        when (action) {
            Intent.ACTION_SCREEN_OFF -> value = true
            Intent.ACTION_USER_PRESENT -> value = false
        }
    }

    /** Re-reads the keyguard; an unavailable service keeps the cached (closed) value. */
    fun refreshFrom(context: Context) {
        val keyguard = context.getSystemService(KeyguardManager::class.java) ?: return
        value = keyguard.isKeyguardLocked
    }

    private val receiver =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                intent.action?.let(::onAction)
            }
        }

    fun register(context: Context) {
        val filter =
            IntentFilter().apply {
                addAction(Intent.ACTION_SCREEN_OFF)
                addAction(Intent.ACTION_USER_PRESENT)
            }
        // System broadcasts only; no other app may feed the state.
        ContextCompat.registerReceiver(
            context,
            receiver,
            filter,
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    fun unregister(context: Context) {
        context.unregisterReceiver(receiver)
    }
}
