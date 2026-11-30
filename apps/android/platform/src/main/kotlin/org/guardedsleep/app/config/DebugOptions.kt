package org.guardedsleep.app.config

import org.guardedsleep.app.platform.BuildConfig

/** What one debug launch asks for; null durations keep the production values. */
data class DebugKnobs(
    val relayOnly: Boolean,
    val autoListen: Boolean,
    val heartbeatMs: Long?,
    val alarmAfterMs: Long?,
    val noiseHoldMs: Long? = null,
)

/**
 * Test knobs of the emulator gate. Only the debug-only `DebugLaunchActivity` writes them; every
 * reader is additionally guarded by [BuildConfig.DEBUG], so a release build ignores them.
 */
object DebugOptions {
    @Volatile private var relayOnlyValue = false
    @Volatile private var autoListenValue = false
    @Volatile private var heartbeatMsValue: Long? = null
    @Volatile private var alarmAfterMsValue: Long? = null
    @Volatile private var noiseHoldMsValue: Long? = null

    val relayOnly: Boolean
        get() = BuildConfig.DEBUG && relayOnlyValue

    val autoListen: Boolean
        get() = BuildConfig.DEBUG && autoListenValue

    val heartbeatMs: Long?
        get() = if (BuildConfig.DEBUG) heartbeatMsValue else null

    val alarmAfterMs: Long?
        get() = if (BuildConfig.DEBUG) alarmAfterMsValue else null

    val noiseHoldMs: Long?
        get() = if (BuildConfig.DEBUG) noiseHoldMsValue else null

    fun set(knobs: DebugKnobs) {
        noiseHoldMsValue = knobs.noiseHoldMs
        relayOnlyValue = knobs.relayOnly
        autoListenValue = knobs.autoListen
        heartbeatMsValue = knobs.heartbeatMs
        alarmAfterMsValue = knobs.alarmAfterMs
    }

    /**
     * Only the relay-only knob, for the UI journey (gate AC-12): the emulators cannot reach each
     * other's host candidates, so the journey pairs through the UI and then asks for relay-only
     * media, like the debug launch does. Everything else stays as it is.
     */
    fun setRelayOnly(relayOnly: Boolean) {
        relayOnlyValue = relayOnly
    }
}
