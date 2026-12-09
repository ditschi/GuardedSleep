package org.guardedsleep.app.acceptance

import org.guardedsleep.app.fixtures.Acceptance
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Default names of a saved connection and the name of this device (`pairing` "Default name on the
 * parent unit" and "on the baby unit", `device-setup`), over TestPhones with real pairings.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class DefaultNamesAcceptanceTest {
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

    private fun fresh() =
        Acceptance.withSavedConnections(tmp.newFolder("phones"), babySaved = 0, parentSaved = 0)
            .also { world = it }

    /** One more pairing: the baby shows an invite, the parent scans it, then both stand down. */
    private fun Acceptance.pairOnce() {
        baby.setsUpNewDevice()
        parent.scansTheInviteOf(baby)
        baby.stops()
        parent.stops()
    }

    // spec: pairing/default-name-on-the-parent-unit
    @Test
    fun aParentNamesTwoNamelessBabyDevicesByNumber() {
        val world = fresh()
        world.pairOnce()
        world.pairOnce()
        world.parent.seesSavedConnectionsNamed("Baby device", "Baby device 2")
    }

    // spec: pairing/default-name-on-the-parent-unit
    // spec: pairing/default-name-from-the-baby-device
    // spec: pairing/baby-name-already-used
    @Test
    fun aBabyDeviceThatSentANameIsSavedUnderItAndADuplicateFallsBack() {
        val world = fresh()
        world.baby.hasDeviceNameSetTo("Nursery")
        world.pairOnce()
        world.pairOnce()
        world.parent.seesSavedConnectionsNamed("Nursery", "Baby device")
    }

    // spec: pairing/default-name-on-the-parent-unit
    // spec: pairing/default-name-does-not-follow-the-list
    @Test
    fun afterForgettingTheFirstTheNextPairingTakesTheFirstFreeDefault() {
        val world = fresh()
        world.pairOnce()
        world.pairOnce()
        world.parent.forgetsSavedConnectionNamed("Baby device")
        // The baby holds at most two parent devices (cap 2): it frees a place too.
        world.baby.forgetsSavedConnectionNamed("Parent device")
        world.pairOnce()
        world.parent.seesSavedConnectionsNamed("Baby device", "Baby device 2")
    }

    // spec: pairing/default-name-on-the-baby-unit
    @Test
    fun aBabyDeviceNamesItsParentsByTheNameTheyChoseOrByNumber() {
        val world = fresh()
        world.parent.hasDeviceNameSetTo("Dad's phone")
        world.pairOnce()
        world.parent.hasDeviceNameSetTo("")
        world.pairOnce()
        // The baby holds at most two parent devices (cap 2): forget one, then the next one finds
        // "Parent device" taken. The list runs in slot order, and the new one took the freed slot.
        world.baby.forgetsSavedConnectionNamed("Dad's phone")
        world.pairOnce()
        world.baby.seesSavedConnectionsNamed("Parent device 2", "Parent device")
    }

    // spec: pairing/parent-without-a-device-name
    @Test
    fun emptyDeviceNamesStillCompleteTheFirstVerification() {
        val world = fresh()
        world.baby.setsUpNewDevice()
        world.parent.scansTheInviteOf(world.baby)
        world.baby.seesConnected()
        world.parent.seesConnected()
        world.baby.seesSavedConnections(1)
        world.parent.seesSavedConnections(1)
    }

    // spec: device-setup/name-set-by-the-user
    // spec: device-setup/baby-unit-sends-its-name
    // spec: device-setup/changing-the-name-later
    @Test
    fun theNameOfThisDeviceIsSavedOnThePeerAndLaterChangesRenameNothing() {
        val world = fresh()
        world.parent.hasDeviceNameSetTo("Mum")
        world.baby.hasDeviceNameSetTo("Nursery")
        world.pairOnce()
        world.baby.seesSavedConnectionsNamed("Mum")
        world.parent.seesSavedConnectionsNamed("Nursery")
        world.parent.hasDeviceNameSetTo("Anna")
        world.baby.hasDeviceNameSetTo("Anna")
        world.baby.seesSavedConnectionsNamed("Mum")
        world.parent.seesSavedConnectionsNamed("Nursery")
    }

    @Test
    fun aLongPeerNameIsCutToThirtyBeforeTheDuplicateCheck() {
        val world = fresh()
        val long = "N".repeat(40)
        world.baby.hasDeviceNameSetTo(long)
        world.pairOnce()
        world.pairOnce()
        world.parent.seesSavedConnectionsNamed("N".repeat(30), "Baby device")
    }

    // spec: pairing/peer-name-already-used
    @Test
    fun aSecondParentThatSendsTheSameNameIsSavedUnderTheDefault() {
        val world = fresh()
        world.parent.hasDeviceNameSetTo("Mum")
        world.pairOnce()
        world.pairOnce()
        world.baby.seesSavedConnectionsNamed("Mum", "Parent device")
    }
}
