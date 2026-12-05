package org.guardedsleep.app.alerts

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/**
 * The screen flash as the alert layer sees it: lit or dark. It is a bright layer over the app, not
 * the camera LED, so it needs no camera API or permission.
 */
interface ScreenFlash {
    fun set(lit: Boolean)

    /** What the UI draws; a flash that has no screen stays dark. */
    val lit: StateFlow<Boolean>
        get() = DARK

    /** Does nothing: no screen is wired. */
    object None : ScreenFlash {
        override fun set(lit: Boolean) {}
    }

    private companion object {
        val DARK: StateFlow<Boolean> = MutableStateFlow(false)
    }
}

/** Publishes the lit state to the UI through [AlertSink.flashLit]. */
class LitScreenFlash : ScreenFlash {
    private val state = MutableStateFlow(false)

    override val lit: StateFlow<Boolean>
        get() = state

    override fun set(lit: Boolean) {
        state.value = lit
    }
}
