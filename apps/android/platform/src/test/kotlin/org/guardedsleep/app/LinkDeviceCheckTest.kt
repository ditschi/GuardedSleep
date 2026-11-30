package org.guardedsleep.app

import java.util.concurrent.CountDownLatch
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.readiness.DeviceChecker
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.DeviceCheckReason
import org.guardedsleep.app.ui.model.MailboxReach
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The baby device check of the link controller. */
class LinkDeviceCheckTest : LinkHarness() {
    // ---- baby device check ---------------------------------------------------------------------

    @Test
    fun theDeviceCheckIsUnknownWhileRunningThenPublishesTheResult() {
        val env = FakeDeviceEnv().apply { gate = CountDownLatch(1) }
        val baby = unit("dc-run", Role.BABY, UnitOptions(deviceChecker = DeviceChecker(env)))
        baby.controller.runDeviceCheck()
        assertEquals(DeviceCheck.UNKNOWN, baby.controller.app.value.deviceCheck)
        env.gate!!.countDown()
        awaitReal("the result") { baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN }
        val app = baby.controller.app.value
        assertEquals(DeviceCheck.OK, app.deviceCheck)
        // The invite set (settings list) is probed; only the host reaches the state.
        assertEquals(listOf("wss://fake.example"), env.probed.toList())
        assertEquals(listOf(MailboxReach("fake.example", true)), app.deviceCheckMailboxes)
    }

    @Test
    fun anUnreachableMailboxIsNotRecommendedAndStillAllowsMonitoring() {
        val env = FakeDeviceEnv().apply { reachable = false }
        val baby = unit("dc-none", Role.BABY, UnitOptions(deviceChecker = DeviceChecker(env)))
        baby.controller.runDeviceCheck()
        awaitReal("the result") { baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN }
        assertEquals(DeviceCheck.NOT_RECOMMENDED, baby.controller.app.value.deviceCheck)
        assertEquals(
            listOf(DeviceCheckReason.NO_MAILBOX_REACHABLE),
            baby.controller.app.value.deviceCheckReasons,
        )
    }

    @Test
    fun aStaleDeviceCheckResultIsDropped() {
        val env = FakeDeviceEnv().apply { gate = CountDownLatch(1) }
        val baby = unit("dc-stale", Role.BABY, UnitOptions(deviceChecker = DeviceChecker(env)))
        // The first run blocks on the gate and would say "unreachable"; the second is newer.
        env.reachableByCall = listOf(false, true)
        baby.controller.runDeviceCheck()
        awaitReal("first probe started") { env.probed.size == 1 }
        baby.controller.runDeviceCheck(force = true)
        env.gate!!.countDown()
        // The one worker ran the dropped first check before the second, so this is the second's.
        awaitReal("the newer result") {
            baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN
        }
        assertEquals(DeviceCheck.OK, baby.controller.app.value.deviceCheck)
        assertEquals(
            listOf(true),
            baby.controller.app.value.deviceCheckMailboxes.map { it.reachable },
        )
    }

    @Test
    fun theParentDoesNotRunADeviceCheck() {
        val env = FakeDeviceEnv()
        val parent = unit("dc-parent", Role.PARENT, UnitOptions(deviceChecker = DeviceChecker(env)))
        parent.controller.runDeviceCheck()
        assertEquals(0, env.probed.size)
        assertEquals(DeviceCheck.UNKNOWN, parent.controller.app.value.deviceCheck)
    }

    @Test
    fun theBabyNeverSetsTheSpeakerRouteWhileTheParentDoes() {
        val baby = unit("route-baby", Role.BABY)
        seedRecord(baby, listOf(StoredMailbox("relay", "wss://own.example")))
        baby.controller.startMonitoring()
        awaitReal("the baby run started") { baby.controller.app.value.monitoring }
        baby.controller.updateSettings { it.copy(alertOutput = AlertOutput.SPEAKER_ONLY) }
        baby.controller.updateSettings { it.copy(alertOutput = AlertOutput.DEFAULT) }
        baby.controller.stopMonitoring()

        val parent = unit("route-parent", Role.PARENT)
        seedRecord(parent, listOf(StoredMailbox("relay", "wss://own.example")))
        parent.controller.startMonitoring()
        awaitReal("the parent run started") { parent.controller.app.value.monitoring }
        parent.controller.updateSettings { it.copy(alertOutput = AlertOutput.SPEAKER_ONLY) }
        awaitReal("the parent applied its route") { net.speakerOnlyCalls.any { !it.first } }
        parent.controller.stopMonitoring()

        assertTrue("the baby never calls setSpeakerOnly", net.speakerOnlyCalls.none { it.first })
    }

    @Test
    fun theMicrophoneIsNotSampledWhileARunHoldsIt() {
        val env = FakeDeviceEnv()
        val baby = unit("dc-mic", Role.BABY, UnitOptions(deviceChecker = DeviceChecker(env)))
        baby.controller.runDeviceCheck()
        awaitReal("idle result") { baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN }
        assertEquals(1, env.micSamples.get())

        // A saved record: its stored relay set is probed, not the settings list.
        seedRecord(baby, listOf(StoredMailbox("relay", "wss://own.example")))
        baby.controller.startMonitoring()
        awaitReal("the run started") { baby.controller.app.value.monitoring }
        env.probed.clear()
        baby.controller.runDeviceCheck()
        awaitReal("running result") { env.probed.isNotEmpty() }
        awaitReal("published") { baby.controller.app.value.deviceCheckMailboxes.size == 1 }
        assertEquals(1, env.micSamples.get())
        assertEquals(listOf("wss://own.example"), env.probed.toList())
        assertEquals("own.example", baby.controller.app.value.deviceCheckMailboxes[0].host)
    }

    @Test
    fun aFreshResultIsReusedAndCheckAgainForcesANewOne() {
        val env = FakeDeviceEnv()
        val clock = FakeClock()
        val baby =
            unit(
                "dc-reuse",
                Role.BABY,
                UnitOptions(deviceChecker = DeviceChecker(env), clock = clock),
            )
        baby.controller.runDeviceCheck()
        awaitReal("the result") { baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN }
        assertEquals(1, env.probed.size)

        // A resume right after: no new probes and no "Checking..." state.
        clock.advance(59_000)
        baby.controller.runDeviceCheck()
        assertEquals(DeviceCheck.OK, baby.controller.app.value.deviceCheck)
        assertEquals(1, env.probed.size)

        // "Check again" forces one.
        baby.controller.runDeviceCheck(force = true)
        awaitReal("the forced probe") { env.probed.size == 2 }
        awaitReal("the forced result") {
            baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN
        }

        // An old result is checked anew; an invalidation (role change) clears it.
        clock.advance(61_000)
        baby.controller.runDeviceCheck()
        awaitReal("the aged probe") { env.probed.size == 3 }
        awaitReal("the aged result") {
            baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN
        }
        baby.controller.chooseRole(Role.PARENT)
        baby.controller.chooseRole(Role.BABY)
        assertEquals(DeviceCheck.UNKNOWN, baby.controller.app.value.deviceCheck)
        baby.controller.runDeviceCheck()
        awaitReal("the check after the invalidation") { env.probed.size == 4 }
    }

    @Test
    fun startingARunCancelsTheMicSampleAndDropsTheResult() {
        val env =
            FakeDeviceEnv().apply {
                micBlocks = true
                reachable = false
            }
        val baby = unit("dc-cancel", Role.BABY, UnitOptions(deviceChecker = DeviceChecker(env)))
        seedRecord(baby, listOf(StoredMailbox("relay", "wss://own.example")))
        baby.controller.runDeviceCheck()
        awaitReal("the sample started") { env.micStarted.count == 0L }
        baby.controller.startMonitoring()
        awaitReal("the sample was cancelled") { env.micCancelled.count == 0L }
        // The start dropped the check's state at once; its late result must not come back.
        assertEquals(DeviceCheck.UNKNOWN, baby.controller.app.value.deviceCheck)
        // A later check (the run holds the mic, so it skips the sample) runs after the cancelled
        // one on the same worker and publishes its own result.
        env.reachable = true
        env.probed.clear()
        baby.controller.runDeviceCheck()
        awaitReal("the next result") {
            baby.controller.app.value.deviceCheck != DeviceCheck.UNKNOWN
        }
        assertEquals(1, env.micSamples.get())
        assertEquals(
            listOf(true),
            baby.controller.app.value.deviceCheckMailboxes.map { it.reachable },
        )
    }
}
