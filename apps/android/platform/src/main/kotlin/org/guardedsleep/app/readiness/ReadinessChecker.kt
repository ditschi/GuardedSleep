package org.guardedsleep.app.readiness

import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.OwnBattery
import org.guardedsleep.app.link.ReadinessProvider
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

    /** The highest alarm stream volume step, to tell "below half" from "loud enough". */
    fun alarmVolumeMax(): Int

    fun headphonesConnected(): Boolean

    /** The ringer is on silent (stub, 5.3 red). */
    fun silentMode(): Boolean = false

    /** Do Not Disturb filters interruptions (stub, 5.3 red). */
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

    override fun check(): List<ReadinessIssue> {
        val volume = env.alarmVolume()
        return listOfNotNull(
            ReadinessIssue.NOTIFICATIONS_BLOCKED.takeIf { !env.notificationsEnabled() },
            ReadinessIssue.FULL_SCREEN_BLOCKED.takeIf { !env.fullScreenAllowed() },
            ReadinessIssue.ALARM_VOLUME_ZERO.takeIf { volume <= 0 },
            ReadinessIssue.DND_BYPASS_MISSING.takeIf { !env.dndBypassAllowed() },
            ReadinessIssue.BATTERY_OPTIMIZED.takeIf { !env.batteryOptimizationIgnored() },
            ReadinessIssue.PARENT_BATTERY_LOW.takeIf { batteryLow() },
            ReadinessIssue.HEADPHONES_CONNECTED.takeIf { headphonesAudible() },
            ReadinessIssue.NEVER_TESTED.takeIf { neverTested() },
            ReadinessIssue.ALARM_VOLUME_LOW.takeIf { volumeLow(volume) },
        )
    }

    /**
     * Headphones matter only while the alert follows the system routing ("Speaker only" fixes it).
     */
    private fun headphonesAudible(): Boolean =
        settings.current.settings.alertOutput == AlertOutput.DEFAULT && env.headphonesConnected()

    private fun batteryLow(): Boolean {
        val pct = env.ownBatteryPct() ?: return false
        return pct < LOW_BATTERY_PCT && !env.ownCharging()
    }

    private fun neverTested(): Boolean {
        val lastTest = settings.current.lastTestWallMs ?: return true
        return clock.wallMs() - lastTest > TEST_MAX_AGE_MS
    }

    private fun volumeLow(volume: Int): Boolean = volume > 0 && volume * 2 < env.alarmVolumeMax()

    companion object {
        const val LOW_BATTERY_PCT = 20
        const val TEST_MAX_AGE_MS = 30L * 24 * 60 * 60 * 1000
        const val RECHECK_MS = 5L * 60_000L
    }
}
