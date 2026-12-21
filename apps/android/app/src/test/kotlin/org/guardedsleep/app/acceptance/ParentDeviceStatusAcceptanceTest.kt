package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentDeviceStatus.ALLOWED
import org.guardedsleep.app.ui.model.ParentDeviceStatus.CONNECTED
import org.guardedsleep.app.ui.model.ParentDeviceStatus.NOT_CONNECTED
import org.guardedsleep.app.ui.model.ParentDeviceStatus.PLACES_FULL
import org.guardedsleep.app.ui.model.ParentDeviceStatus.RECONNECTING
import org.guardedsleep.app.ui.model.ParentDeviceStatus.STOPPED_ON_PARENT
import org.guardedsleep.app.ui.model.ParentDeviceStatus.WAITING
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * `baby-parent-devices-list` slices 1 and 2: the baby unit's Parent devices list shows one status
 * per saved parent device (the core hub decides) and "Allow" only where it acts. Place 1 is Mum's
 * phone, place 2 Dad's phone, place 3 Grandma's tablet.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ParentDeviceStatusAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private var world: Acceptance? = null

    @Before
    fun grantMicrophone() {
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
    }

    @After fun tearDown() = world?.close() ?: Unit

    /** Three saved parent devices; the ones in [listening] connect, the others never start. */
    private fun night(listening: Int): Acceptance {
        val night = Acceptance.withSeveralParents(tmp.newFolder("phones"), count = 3)
        world = night
        night.parents.drop(listening).forEach { it.stops() }
        night.baby.stops()
        night.baby.starts()
        night.parents.take(listening).forEach {
            it.stops()
            it.starts()
        }
        night.parents.take(listening).forEach {
            it.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        }
        return night
    }

    // spec: link-supervision/both-parents-connected
    // spec: link-supervision/nothing-to-tap-that-disconnects-failure-guard
    @Test
    fun bothConnectedAndTheThirdDeviceFindsBothPlacesHeld() {
        val night = night(listening = 2)
        night.passes(5.minutes)
        val baby = night.baby
        baby.seesParentDevice(1, CONNECTED)
        baby.seesParentDevice(2, CONNECTED)
        baby.seesParentDevice(3, PLACES_FULL)
        (1..3).forEach { baby.offersNoAllowOn(it) }
    }

    // spec: link-supervision/dad-drops-past-his-grace-period
    // spec: link-supervision/probe-is-not-allowed-failure-guard
    @Test
    fun dadDropsIsReconnectingThenReleasedAndAProbeIsNotAllowed() {
        val night = night(listening = 2)
        val (_, dad) = night.parents
        night.passes(2.minutes)
        dad.isKilled() // the harness drops the network per role, not per phone
        night.passes(3.minutes)
        night.baby.seesParentDevice(2, RECONNECTING)
        night.baby.offersNoAllowOn(2)
        night.passes(8.minutes)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        night.baby.offersAllowOn(2)
        // The probe opens the link for a minute, and again 10 minutes later: still not allowed.
        night.passes(20.seconds)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        night.passes(10.minutes)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        night.baby.offersAllowOn(2)
        night.baby.seesParentDevice(1, CONNECTED)
    }

    // spec: link-supervision/last-parent-away
    @Test
    fun theLastParentIsReconnectingForAsLongAsSheIsAway() {
        val night = night(listening = 1)
        night.passes(3.minutes)
        night.parents[0].networkDown()
        repeat(6) {
            night.passes(5.minutes)
            night.baby.seesParentDevice(1, RECONNECTING)
            night.baby.offersNoAllowOn(1)
        }
    }

    // spec: link-supervision/waiting-in-the-join-window
    @Test
    fun aDeviceThatHasNotConnectedYetIsWaitingInTheJoinWindow() {
        val night = night(listening = 1)
        night.passes(30.seconds)
        night.baby.seesParentDevice(1, CONNECTED)
        night.baby.seesParentDevice(3, WAITING)
        night.baby.offersNoAllowOn(3)
    }

    // spec: link-supervision/stopped-on-the-parent-device
    @Test
    fun aParentThatStoppedOnPurposeShowsThat() {
        val night = night(listening = 1)
        night.passes(3.minutes)
        night.parents[0].stops()
        night.passes(30.seconds)
        night.baby.seesParentDevice(1, STOPPED_ON_PARENT)
        night.baby.offersNoAllowOn(1)
    }

    // spec: link-supervision/no-status-outside-monitoring
    @Test
    fun noStatusOutsideMonitoring() {
        val night = night(listening = 2)
        night.baby.stops()
        night.passes(10.seconds)
        night.baby.seesNoParentDeviceStatus()
    }

    // spec: link-supervision/dad-is-allowed-back
    @Test
    fun dadIsAllowedBackAndConnects() {
        val night = night(listening = 1)
        night.passes(10.minutes)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        night.baby.allowsParentDevice(2)
        night.baby.seesParentDevice(2, ALLOWED)
        night.passes(30.seconds)
        night.parents[1].starts()
        night.parents[1].eventuallySees(LinkPhase.CONNECTED, within = 1.minutes)
        night.baby.seesParentDevice(2, CONNECTED)
    }

    // spec: link-supervision/allowed-window-ends-unused
    @Test
    fun anUnusedAllowedWindowEndsWithoutASound() {
        val night = night(listening = 1)
        night.passes(10.minutes)
        night.baby.allowsParentDevice(2)
        night.baby.seesParentDevice(2, ALLOWED)
        night.baby.offersNoAllowOn(2)
        night.passes(2.minutes + 5.seconds)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        night.baby.offersAllowOn(2)
        night.parents[0].hasNoAlarm()
    }

    // spec: link-supervision/allow-opens-every-released-device
    @Test
    fun allowOpensEveryReleasedDevice() {
        val night = night(listening = 1)
        night.passes(10.minutes)
        night.baby.allowsParentDevice(2)
        night.baby.seesParentDevice(2, ALLOWED)
        night.baby.seesParentDevice(3, ALLOWED)
    }

    // spec: link-supervision/allow-on-the-baby-unit-is-not-a-parent-rejoin
    @Test
    fun allowOnTheBabyUnitDoesNotCountAsAParentRejoin() {
        val night = night(listening = 1)
        night.passes(10.minutes)
        val mum = night.parents[0]
        repeat(6) {
            mum.letsAnotherParentJoin()
            night.passes(3.minutes)
        }
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        // The 6 parent rejoins are used up: a seventh opens nothing ...
        mum.letsAnotherParentJoin()
        night.passes(10.seconds)
        night.baby.seesParentDevice(2, NOT_CONNECTED)
        // ... but the baby unit still opens a window.
        night.baby.allowsParentDevice(2)
        night.baby.seesParentDevice(2, ALLOWED)
    }
}
