package org.guardedsleep.app

import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import org.guardedsleep.app.ui.GuardedSleepRoot
import org.guardedsleep.app.ui.common.LocalManageGate
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUnlockGate
import org.guardedsleep.app.ui.common.SecureWindow
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.Role

@OptIn(ExperimentalComposeUiApi::class)
class MainActivity : ComponentActivity() {
    private val overKeyguard = OverKeyguardRefresh()

    override fun attachBaseContext(base: Context) {
        // Android 12 and older: start in the stored language (the settings load synchronously).
        val app = base.applicationContext as? GuardedSleepApp
        super.attachBaseContext(
            AppLocale.wrap(base, app?.graph?.settings?.current?.settings?.language)
        )
    }

    /**
     * The pairing code and an invite code are secrets, and the monitor over the lock screen shows a
     * name and a level to anyone: no screenshots, recents thumbnail or screen recording then.
     */
    private fun keepSecretsOutOfScreenshots(controller: AppController) {
        lifecycleScope.launch {
            combine(
                    controller.pairing.map { it?.codePayload != null },
                    controller.parent.map { it.invite != null },
                    snapshotFlow { overKeyguard.value },
                ) { code, invite, over ->
                    code || invite || over
                }
                .distinctUntilChanged()
                .collect { shown ->
                    SecureWindow.set(window, "main-secrets", shown)
                }
        }
    }

    /** The baby unit's own invite code is a secret as well: its own reason on the same window. */
    private fun keepBabyInviteOutOfScreenshots(controller: AppController) {
        lifecycleScope.launch {
            controller.baby
                .map { it.invite is InviteUi.Showing || it.invite is InviteUi.Joined }
                .distinctUntilChanged()
                .collect { shown -> SecureWindow.set(window, "baby-invite", shown) }
        }
    }

    /** The invite lock port asks the resumed activity to unlock; nothing waits for the result. */
    private fun offerUnlockWhileResumed() {
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.RESUMED) {
                try {
                    graph().unlockRequester = {
                        ActivityKeyguardDismisser(this@MainActivity).dismiss {}
                    }
                } finally {
                    graph().unlockRequester = null
                }
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val controller = controllerProvider(this)
        // The language choice applies at once (per-app locale API, see AppLocale).
        lifecycleScope.launch {
            controller.settings
                .map { it.language }
                .distinctUntilChanged()
                .collect { AppLocale.apply(this@MainActivity, it) }
        }
        // The baby phone never vibrates or clicks, not even for a touch (ADR-018 §3.1).
        lifecycleScope.launch {
            controller.app
                .map { it.role == Role.BABY }
                .collect { baby ->
                    window.decorView.isHapticFeedbackEnabled = !baby
                    window.decorView.isSoundEffectsEnabled = !baby
                }
        }
        keepSecretsOutOfScreenshots(controller)
        keepBabyInviteOutOfScreenshots(controller)
        // Over the lock screen only while a session runs; no turn-screen-on, no keep-screen-on, so
        // the system timeout rules (`lock-screen-status`, design D4).
        val lockSurface = lockSurfaceProvider(this) ?: WindowLockSurface(this)
        lifecycleScope.launch {
            controller.app.map { it.monitoring }.distinctUntilChanged().collect(lockSurface::show)
        }
        // No recents screenshot of the monitor while a session runs (design D3).
        lifecycleScope.launch {
            controller.app
                .map { it.monitoring }
                .distinctUntilChanged()
                .collect { running -> lockSurface.recentsScreenshots(!running) }
        }
        // Talk over the keyguard only while this activity shows the parent monitor (design D6).
        lifecycleScope.launch {
            repeatOnLifecycle(Lifecycle.State.RESUMED) {
                try {
                    controller.app
                        .map { it.monitoring && it.role == Role.PARENT }
                        .distinctUntilChanged()
                        .collect { graph().monitorShownOverKeyguard = it }
                } finally {
                    graph().monitorShownOverKeyguard = false
                }
            }
        }
        offerUnlockWhileResumed()
        overKeyguard.register(this)
        val unlockGate = KeyguardUnlockGate(this)
        val manageGate = KeyguardManageGate(this)
        setContent {
            CompositionLocalProvider(
                LocalOverKeyguard provides overKeyguard.value,
                LocalUnlockGate provides unlockGate,
                LocalManageGate provides manageGate,
            ) {
                Box(Modifier.fillMaxSize().semantics { testTagsAsResourceId = true }) {
                    GuardedSleepRoot(controller)
                }
            }
        }
    }

    override fun onStart() {
        super.onStart()
        overKeyguard.refreshFrom(this)
        graph().controller.onForeground()
    }

    override fun onResume() {
        super.onResume()
        overKeyguard.refreshFrom(this)
        graph().controller.refreshReadiness()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) overKeyguard.refreshFrom(this)
    }

    override fun onDestroy() {
        overKeyguard.unregister(this)
        super.onDestroy()
    }

    companion object {
        /** Test seams; replaced by tests that need no real app graph. */
        internal var controllerProvider: (MainActivity) -> AppController = { it.graph().controller }
        internal var lockSurfaceProvider: (MainActivity) -> LockSurface? = { null }
    }
}
