package org.guardedsleep.app

import android.app.Activity
import android.app.KeyguardManager
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import org.guardedsleep.app.ui.model.AppController

/**
 * Target of the ongoing notification (`lock-screen-status`, design D4). It has no UI and is
 * `showWhenLocked` in the manifest, so a tap on the lock screen needs no unlock while a session
 * runs. Extras are ignored: the destination never depends on the incoming intent.
 */
class LockScreenEntryActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (controllerProvider(this).app.value.monitoring) {
            openMonitor()
        } else {
            requestDismiss(this) { openMonitor() }
        }
    }

    private fun openMonitor() {
        startActivity(Intent(this, MainActivity::class.java))
        finish()
    }

    companion object {
        /** Test seams; replaced by tests that need no real app graph. */
        internal var controllerProvider: (LockScreenEntryActivity) -> AppController = {
            it.graph().controller
        }

        /** Asks the system to dismiss the keyguard, then runs the callback on success. */
        internal var requestDismiss: (Activity, () -> Unit) -> Unit = { activity, onSuccess ->
            activity
                .getSystemService(KeyguardManager::class.java)
                .requestDismissKeyguard(
                    activity,
                    object : KeyguardManager.KeyguardDismissCallback() {
                        override fun onDismissSucceeded() = onSuccess()

                        override fun onDismissCancelled() = activity.finish()

                        override fun onDismissError() = activity.finish()
                    },
                )
        }
    }
}
