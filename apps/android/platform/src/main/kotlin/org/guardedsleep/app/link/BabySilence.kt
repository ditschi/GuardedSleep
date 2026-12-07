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
        // Read the real rule, not the model: the system may have removed it behind our back.
        val wasOn = runCatching { silence.readDeviceStatus().quietActive }.getOrNull() == true
        val active = silence.activate()
        // Only a request that really turned quiet mode on names the parent; an already-on rule
        // keeps whatever line it had.
        publish(active, byParent = if (wasOn) null else active)
        return silence.readDeviceStatus()
    }

    private fun publish(active: Boolean?, byParent: Boolean? = null) =
        babyModel.setSilence(active, silence.hasAccess(), byParent)
}
