package org.guardedsleep.app.link

import org.guardedsleep.app.config.AppDefaults
import uniffi.guardedsleep_core.DeviceStatus

/**
 * What the baby device last told the core about itself, and whether a new reading is worth sending:
 * a changed reading (battery in steps of 5) or the periodic resend.
 */
internal class SentDeviceStatus {
    private var last: DeviceStatus? = null
    private var lastAt = ElapsedMs.ZERO

    /** True (and remembered as sent) when [status] is due at [now]. */
    fun takeIfDue(status: DeviceStatus, now: ElapsedMs): Boolean {
        val due =
            status.rounded() != last?.rounded() ||
                now - lastAt >= AppDefaults.DEVICE_STATUS_RESEND_MS
        if (due) record(status, now)
        return due
    }

    fun record(status: DeviceStatus, now: ElapsedMs) {
        last = status
        lastAt = now
    }

    private fun DeviceStatus.rounded() =
        copy(batteryPct = batteryPct?.let { (it.toInt() / 5 * 5).toUByte() })
}
