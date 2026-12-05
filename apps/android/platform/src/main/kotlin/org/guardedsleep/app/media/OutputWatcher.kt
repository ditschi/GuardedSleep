package org.guardedsleep.app.media

import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioManager
import org.guardedsleep.app.ui.model.OutputUi

/**
 * Follows the system audio route (`parent-alerts` "Alert output follows the system route"): names
 * the output and, when it drops back to the phone, which type was lost. The system itself moves the
 * alarm playback to the phone speaker; this only reports it. The device name goes to [onChange] for
 * the screen and nowhere else.
 */
class OutputWatcher(
    private val audio: AudioManager?,
    private val onChange: (OutputUi) -> Unit,
) {
    private var route: OutputRoute = OutputRoute.Phone

    private val callback =
        object : AudioDeviceCallback() {
            override fun onAudioDevicesAdded(addedDevices: Array<out AudioDeviceInfo>) = refresh()

            override fun onAudioDevicesRemoved(removedDevices: Array<out AudioDeviceInfo>) =
                refresh()
        }

    /** Reads the current route once and then follows every device change. */
    fun start() {
        val am = audio ?: return
        route = current(am)
        onChange(OutputRoutes.ui(route, null))
        am.registerAudioDeviceCallback(callback, null)
    }

    @Synchronized
    private fun refresh() {
        val am = audio ?: return
        val next = current(am)
        if (next == route) return
        val hint = OutputRoutes.fallback(route, next)
        route = next
        onChange(OutputRoutes.ui(next, hint))
    }

    private fun current(am: AudioManager): OutputRoute =
        OutputRoutes.of(
            am.getDevices(AudioManager.GET_DEVICES_OUTPUTS).map {
                NamedOutput(it.type, it.productName?.toString())
            }
        )
}
