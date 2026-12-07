package org.guardedsleep.app.readiness

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import kotlin.time.Duration
import org.guardedsleep.app.net.GuardedConnections

/** The real phone behind the baby device check, one part per thing it asks about. */
class AndroidDeviceCheckEnv(context: Context, connections: GuardedConnections) :
    PhonePermissions by AndroidPhonePermissions(context),
    PowerState by AndroidPowerState(context),
    DeviceProbes by AndroidDeviceProbes(connections),
    DeviceCheckEnv

private class AndroidPhonePermissions(private val context: Context) : PhonePermissions {
    override fun micGranted(): Boolean =
        context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
            PackageManager.PERMISSION_GRANTED

    override fun dndAccessGranted(): Boolean =
        context
            .getSystemService(NotificationManager::class.java)
            ?.isNotificationPolicyAccessGranted == true
}

private class AndroidPowerState(context: Context) : PowerState {
    private val battery = BatteryReader(context)

    override fun battery(): BatterySnapshot = battery.snapshot()

    override fun batteryOptimizationIgnored(): Boolean = battery.optimizationIgnored()
}

private class AndroidDeviceProbes(connections: GuardedConnections) : DeviceProbes {
    private val probe = MailboxProbe(connections, DeviceChecker.PROBE_TIMEOUT)

    override fun sampleMicRms(duration: Duration, cancelled: () -> Boolean): Double? =
        MicLevelSampler.sampleRms(duration, cancelled)

    override fun probeMailbox(url: String, timeout: Duration): Boolean =
        probe.reachable(url, timeout)
}
