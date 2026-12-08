package org.guardedsleep.app

import org.guardedsleep.app.fixtures.testSettings
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.readiness.ReadinessEnv
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ReadinessTest {
    @get:Rule val tmp = TemporaryFolder()

    private class Env : ReadinessEnv {
        var notifications = true
        var volume = 5
        var volumeMax = 7
        var fullScreen = true
        var bypass = true
        var batteryOpt = true
        var battery: Int? = 80
        var charging = false
        var headphones = false

        override fun notificationsEnabled() = notifications

        override fun alarmVolume() = volume

        override fun alarmVolumeMax() = volumeMax

        override fun fullScreenAllowed() = fullScreen

        override fun dndBypassAllowed() = bypass

        override fun batteryOptimizationIgnored() = batteryOpt

        override fun ownBatteryPct() = battery

        override fun ownCharging() = charging

        override fun headphonesConnected() = headphones

        override fun bluetoothOutputAddress(): String? = null
    }

    @Test
    fun allGoodExceptNeverTested() {
        val clock = FakeClock()
        val settings = testSettings(tmp.root)
        val checker = ReadinessChecker(Env(), settings, clock)
        assertEquals(listOf(ReadinessIssue.NEVER_TESTED), checker.check())
        settings.update { it.copy(lastTestWallMs = clock.wall - 1000) }
        assertEquals(emptyList<ReadinessIssue>(), checker.check())
        clock.advance(31L * 24 * 3600 * 1000)
        assertEquals(listOf(ReadinessIssue.NEVER_TESTED), checker.check())
    }

    @Test
    fun everythingWrongIsReportedWorstFirst() {
        val env =
            Env().apply {
                notifications = false
                volume = 0
                fullScreen = false
                bypass = false
                batteryOpt = false
                battery = 12
                headphones = true
            }
        val settings = testSettings(tmp.root)
        val issues = ReadinessChecker(env, settings, FakeClock()).check()
        assertEquals(
            listOf(
                ReadinessIssue.NOTIFICATIONS_BLOCKED,
                ReadinessIssue.FULL_SCREEN_BLOCKED,
                ReadinessIssue.ALARM_VOLUME_ZERO,
                ReadinessIssue.DND_BYPASS_MISSING,
                ReadinessIssue.BATTERY_OPTIMIZED,
                ReadinessIssue.PARENT_BATTERY_LOW,
                ReadinessIssue.HEADPHONES_CONNECTED,
                ReadinessIssue.NEVER_TESTED,
            ),
            issues,
        )
    }

    @Test
    fun lowBatteryWhileChargingIsFine() {
        val env =
            Env().apply {
                battery = 10
                charging = true
            }
        val settings = testSettings(tmp.root)
        settings.update { it.copy(lastTestWallMs = Long.MAX_VALUE / 2) }
        assertEquals(
            emptyList<ReadinessIssue>(),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
    }

    @Test
    fun twoFailingItemsNameTheNotificationsFirst() {
        val env =
            Env().apply {
                notifications = false
                battery = 15
            }
        val settings = testSettings(tmp.root)
        settings.update { it.copy(lastTestWallMs = Long.MAX_VALUE / 2) }
        assertEquals(
            listOf(ReadinessIssue.NOTIFICATIONS_BLOCKED, ReadinessIssue.PARENT_BATTERY_LOW),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
    }

    @Test
    fun aLowAlarmVolumeIsAHintRankedBelowEveryFailingItem() {
        val env = Env().apply { volume = 2 } // 2 of 7 is under 30 percent
        val settings = testSettings(tmp.root)
        assertEquals(
            listOf(ReadinessIssue.NEVER_TESTED, ReadinessIssue.ALARM_VOLUME_LOW),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
        settings.update { it.copy(lastTestWallMs = Long.MAX_VALUE / 2) }
        assertEquals(
            listOf(ReadinessIssue.ALARM_VOLUME_LOW),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
        env.volume = 3 // 3 of 7 is above 30 percent: no hint
        assertEquals(
            emptyList<ReadinessIssue>(),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
        env.volume = 0 // zero is a failure, not a hint
        assertEquals(
            listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
            ReadinessChecker(env, settings, FakeClock()).check(),
        )
    }

    @Test
    fun headphonesAreReportedOnlyWhileTheOutputIsTheSystemDefault() {
        val env = Env().apply { headphones = true }
        val settings = testSettings(tmp.root)
        settings.update { it.copy(lastTestWallMs = Long.MAX_VALUE / 2) }
        val checker = ReadinessChecker(env, settings, FakeClock())
        assertEquals(listOf(ReadinessIssue.HEADPHONES_CONNECTED), checker.check())
        settings.update {
            it.copy(settings = it.settings.copy(alertOutput = AlertOutput.SPEAKER_ONLY))
        }
        assertEquals(emptyList<ReadinessIssue>(), checker.check())
        settings.update { it.copy(settings = it.settings.copy(alertOutput = AlertOutput.DEFAULT)) }
        assertEquals(listOf(ReadinessIssue.HEADPHONES_CONNECTED), checker.check())
    }
}
