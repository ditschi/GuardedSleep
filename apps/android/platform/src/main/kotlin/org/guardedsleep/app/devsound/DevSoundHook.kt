package org.guardedsleep.app.devsound

import android.content.Context
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.ui.model.DevSettings

/** The noise gate in effect on the baby device. */
data class GateParams(val threshold: Double, val holdMs: Long)

/**
 * What the platform tells the dev-only sound collector (`spike-sound-classification`). Main code
 * sees only this interface; [DevSoundFactory] exists once in the debug and once in the release
 * source set, and the release one returns null, so a release build holds no collector.
 *
 * Every call comes from a thread that must never fail or wait because of it: implementations catch
 * every throwable and the callers wrap each call in another try/catch.
 */
interface DevSoundHook {
    val pcmSink: PcmSink
    val settings: DevSettings

    /** True while a dev switch is on: the monitoring notification shows the reminder line. */
    val reminder: StateFlow<Boolean>

    fun reminderLine(context: Context): String?

    fun onMicLevel(rms: Double, at: ElapsedMs)

    fun onNoiseSettings(gate: GateParams)

    fun onNoisePaused(paused: Boolean, at: ElapsedMs)

    /** Baby: whether the link to the parent is connected (a noise event can be sent). */
    fun onLinkVerified(verified: Boolean)

    /** Baby: the core handed a noise event (not a probe) to a trusted link at [at]. */
    fun onNoiseEventSent(at: ElapsedMs) = Unit

    fun onMonitoringStart()

    /** Retention, cap and export-expiry sweep; best effort, called now and then. */
    fun sweep()
}
