package org.guardedsleep.app.readiness

import java.security.MessageDigest
import java.security.SecureRandom
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.OwnBattery
import org.guardedsleep.app.link.ReadinessProvider
import org.guardedsleep.app.settings.KeptBluetooth
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.ReadinessIssue

/** Facts about the parent phone, separated from the rules so the rules are testable on the JVM. */
interface ReadinessEnv : AlarmNotifications, AlarmAudio, ParentPower

/** Whether the alarm notifications can reach the parent. */
interface AlarmNotifications {
    fun notificationsEnabled(): Boolean

    fun fullScreenAllowed(): Boolean

    /** Policy access granted and the alarm channels may bypass Do Not Disturb. */
    fun dndBypassAllowed(): Boolean
}

/** Whether the alarm can be heard. */
interface AlarmAudio {
    /** Alarm stream volume, 0 = off. */
    fun alarmVolume(): Int

    /** The highest alarm stream volume step, to tell "30 percent or less" from "loud enough". */
    fun alarmVolumeMax(): Int

    fun headphonesConnected(): Boolean

    /** A Bluetooth output is connected, so the alert may play on a device that is off or away. */
    fun bluetoothConnected(): Boolean = false

    /**
     * What tells the connected Bluetooth output from another one, for "Keep Bluetooth" (stored only
     * as a salted hash); null when none is connected.
     */
    fun bluetoothOutputAddress(): String? = null

    /** The ringer is on silent. */
    fun silentMode(): Boolean = false

    /** Do Not Disturb filters interruptions. */
    fun doNotDisturbOn(): Boolean = false
}

/** The parent phone's battery. */
interface ParentPower {
    fun batteryOptimizationIgnored(): Boolean

    fun ownBatteryPct(): Int?

    fun ownCharging(): Boolean

    /** Percentage and plugged state from one read. */
    fun ownBattery(): BatterySnapshot = BatterySnapshot(ownBatteryPct(), ownCharging(), false)
}

/**
 * Parent readiness check (`parent-alerts` "Readiness check"); worst items first, in the order of
 * that requirement. The hint to raise a low alarm volume is not a failure: it is the last item, so
 * the banner shows it only when nothing else fails.
 */
class ReadinessChecker(
    private val env: ReadinessEnv,
    private val settings: SettingsRepository,
    private val clock: Clock,
) : ReadinessProvider {
    override fun ownBatteryPct(): Int? = env.ownBatteryPct()

    override fun ownBattery(): OwnBattery? =
        env.ownBattery().let { s -> s.pct?.let { OwnBattery(it, s.charging) } }

    /** "Keep Bluetooth": the connected output no longer raises the readiness warning. */
    override fun keepBluetooth() {
        val address = env.bluetoothOutputAddress() ?: return
        settings.update {
            val salt = it.keptBluetooth.salt ?: newSalt()
            it.copy(
                keptBluetooth = KeptBluetooth(salt, it.keptBluetooth.hashes + hashOf(salt, address))
            )
        }
    }

    private fun keptBluetooth(): Boolean {
        val address = env.bluetoothOutputAddress() ?: return false
        val kept = settings.current.keptBluetooth
        val salt = kept.salt ?: return false
        return hashOf(salt, address) in kept.hashes
    }

    private fun newSalt(): String =
        ByteArray(SALT_BYTES).also { SecureRandom().nextBytes(it) }.toHex()

    /** Salted SHA-256 of the device address, as lowercase hex. */
    private fun hashOf(salt: String, address: String): String =
        MessageDigest.getInstance("SHA-256")
            .digest((salt + address).toByteArray(Charsets.UTF_8))
            .toHex()

    private fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }

    override fun check(): List<ReadinessIssue> {
        val volume = env.alarmVolume()
        return listOfNotNull(
            ReadinessIssue.NOTIFICATIONS_BLOCKED.takeIf { !env.notificationsEnabled() },
            ReadinessIssue.FULL_SCREEN_BLOCKED.takeIf { !env.fullScreenAllowed() },
            ReadinessIssue.ALARM_VOLUME_ZERO.takeIf { volume <= 0 },
            ReadinessIssue.DND_BYPASS_MISSING.takeIf { !env.dndBypassAllowed() },
            ReadinessIssue.BATTERY_OPTIMIZED.takeIf { !env.batteryOptimizationIgnored() },
            ReadinessIssue.PARENT_BATTERY_LOW.takeIf { batteryLow() },
            ReadinessIssue.SILENT_MODE.takeIf { env.silentMode() },
            ReadinessIssue.DND_ON.takeIf { env.doNotDisturbOn() },
            ReadinessIssue.HEADPHONES_CONNECTED.takeIf { headphonesAudible() },
            ReadinessIssue.BLUETOOTH_OUTPUT.takeIf { bluetoothAudible() },
            ReadinessIssue.NEVER_TESTED.takeIf { neverTested() },
            ReadinessIssue.ALARM_VOLUME_LOW.takeIf { volumeLow(volume) },
        )
    }

    /**
     * Headphones matter only while the alert follows the system routing ("Speaker only" fixes it).
     */
    private fun headphonesAudible(): Boolean =
        settings.current.settings.alertOutput == AlertOutput.DEFAULT && env.headphonesConnected()

    private fun bluetoothAudible(): Boolean =
        settings.current.settings.alertOutput == AlertOutput.DEFAULT &&
            env.bluetoothConnected() &&
            !keptBluetooth()

    private fun batteryLow(): Boolean {
        val pct = env.ownBatteryPct() ?: return false
        return pct < LOW_BATTERY_PCT && !env.ownCharging()
    }

    private fun neverTested(): Boolean {
        val lastTest = settings.current.lastTestWallMs ?: return true
        return clock.wallMs() - lastTest > TEST_MAX_AGE_MS
    }

    private fun volumeLow(volume: Int): Boolean =
        volume > 0 && volume * 100 <= LOW_VOLUME_PCT * env.alarmVolumeMax()

    companion object {
        const val LOW_BATTERY_PCT = 20

        /** At or below this share of the alarm volume range the hint shows. */
        const val LOW_VOLUME_PCT = 30
        const val TEST_MAX_AGE_MS = 30L * 24 * 60 * 60 * 1000
        private const val SALT_BYTES = 16
        const val RECHECK_MS = 5L * 60_000L
    }
}
