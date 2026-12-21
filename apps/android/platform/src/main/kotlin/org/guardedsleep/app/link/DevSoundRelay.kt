package org.guardedsleep.app.link

import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.devsound.GateParams
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.GateSource
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent

/**
 * The only place the link code talks to the dev-only sound collector
 * (`spike-sound-classification`). The collector is a pure observer: whatever it throws stays here,
 * so it can never change a model, an alert or the link. Without a hook (release builds) every call
 * does nothing.
 */
internal class DevSoundRelay(private val hook: DevSoundHook?) {
    val settings: DevSettings? = runCatching { hook?.settings }.getOrNull()

    /** A baby run starts: the collector learns the gate in effect and housekeeps. */
    fun runStarting(role: Role, config: LinkConfig) {
        if (role != Role.BABY) return
        call {
            it.onNoiseSettings(GateParams(config.noiseThreshold, config.noiseHoldMs.toLong()))
            it.onMonitoringStart()
        }
    }

    /** Any run ended (a stop before a restart too): the hook only cares about the baby role. */
    fun runStopped(role: Role) {
        if (role == Role.BABY) call { it.onMonitoringStop() }
    }

    fun micLevel(rms: Double, at: ElapsedMs) = call { it.onMicLevel(rms, at) }

    fun event(event: LinkEvent, at: ElapsedMs) {
        when (event) {
            is LinkEvent.NoiseGateChanged ->
                if (event.source == GateSource.LOCAL) {
                    call { it.onNoiseSettings(GateParams(event.threshold, event.holdMs.toLong())) }
                }
            is LinkEvent.NoiseAlertSent -> call { it.onNoiseEventSent(at) }
            is LinkEvent.NoisePaused -> call { it.onNoisePaused(event.paused, at) }
            else -> Unit
        }
    }

    private inline fun call(block: (DevSoundHook) -> Unit) {
        val h = hook ?: return
        try {
            block(h)
        } catch (_: Throwable) {}
    }

    companion object {
        val NONE = DevSoundRelay(null)
    }
}
