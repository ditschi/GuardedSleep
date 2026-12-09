package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.testSettings
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.readiness.ReadinessEnv
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * "Keep Bluetooth" dismisses the readiness warning for one device (`parent-alerts` "Readiness
 * warning for a Bluetooth output"). Only a salted hash of the device address is stored: not the
 * address and not the name.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class KeepBluetoothTest {
    @get:Rule val tmp = TemporaryFolder()

    private val settings by lazy { testSettings(tmp.root) }

    private class Env(var address: String?) : ReadinessEnv {
        override fun notificationsEnabled() = true

        override fun alarmVolume() = 5

        override fun alarmVolumeMax() = 10

        override fun fullScreenAllowed() = true

        override fun dndBypassAllowed() = true

        override fun batteryOptimizationIgnored() = true

        override fun ownBatteryPct(): Int? = 80

        override fun ownCharging() = false

        override fun headphonesConnected() = false

        override fun bluetoothConnected() = address != null

        override fun bluetoothOutputAddress() = address
    }

    private val phonak = "AA:BB:CC:DD:EE:01"
    private val pixelBuds = "AA:BB:CC:DD:EE:02"

    @Test
    fun keepingBluetoothDismissesTheWarningForThatDeviceOnly() {
        // spec: parent-alerts/keep-bluetooth-dismisses-the-warning-for-that-device-only
        val env = Env(phonak)
        val checker = ReadinessChecker(env, settings, FakeClock())
        assertTrue(ReadinessIssue.BLUETOOTH_OUTPUT in checker.check())
        checker.keepBluetooth()
        assertFalse(
            "kept device no longer warns",
            ReadinessIssue.BLUETOOTH_OUTPUT in checker.check(),
        )
        env.address = pixelBuds
        assertTrue("another device still warns", ReadinessIssue.BLUETOOTH_OUTPUT in checker.check())
    }

    @Test
    fun theKeptDeviceIsStoredAsASaltedHashNotAsAddressOrName() {
        // spec: parent-alerts/keep-bluetooth-dismisses-the-warning-for-that-device-only
        val checker = ReadinessChecker(Env(phonak), settings, FakeClock())
        checker.keepBluetooth()
        val stored =
            tmp.root
                .walkTopDown()
                .filter { it.isFile }
                .joinToString("\n") { it.readText(Charsets.ISO_8859_1) }
        assertFalse("address stored", stored.contains(phonak, ignoreCase = true))
        assertFalse("name stored", stored.contains("Phonak"))
        assertTrue(
            "a 64 hex digit SHA-256 is stored",
            Regex("[0-9a-f]{64}").containsMatchIn(stored),
        )
        assertTrue(File(tmp.root.path).exists())
    }
}
