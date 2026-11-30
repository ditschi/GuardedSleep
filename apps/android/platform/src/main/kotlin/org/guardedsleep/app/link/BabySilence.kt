package org.guardedsleep.app.link

import org.guardedsleep.app.silence.SilenceGateway
import uniffi.guardedsleep_core.DeviceStatus

/** The baby phone's "silence while monitoring" gateway, kept in step with the baby model. */
internal class BabySilence(
    private val silence: SilenceGateway,
    private val babyModel: BabyModel,
) {
    /** Back to the plain state: nothing active, the access flag as the system says. */
    fun deactivate() {
        silence.deactivate()
        publish(active = null)
    }

    /** Publishes "nothing active" without touching the gateway (a run starts or ends). */
    fun publishInactive() = publish(active = null)

    fun apply(enabled: Boolean) {
        if (enabled) publish(active = silence.activate()) else deactivate()
    }

    fun deviceStatus(): DeviceStatus = silence.readDeviceStatus()

    /** The core asked for quiet now: activate, publish and report the device status. */
    fun applyQuietNow(): DeviceStatus {
        publish(active = silence.activate())
        return silence.readDeviceStatus()
    }

    private fun publish(active: Boolean?) = babyModel.setSilence(active, silence.hasAccess())
}
