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

/** The cap of saved connections per role (`pairing`, `device-setup`), over TestPhones. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SavedConnectionsAcceptanceTest {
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

    private fun worldWith(babySaved: Int, parentSaved: Int, pinned: Boolean = false) =
        Acceptance.withSavedConnections(tmp.newFolder("phones"), babySaved, parentSaved, pinned)
            .also { world = it }

    // spec: pairing/third-baby-device-on-a-parent-device
    @Test
    fun aParentWithTwoSavedBabyDevicesPairsAThird() {
        val world = worldWith(babySaved = 0, parentSaved = 2)
        world.baby.setsUpNewDevice()
        world.baby.seesInvite()
        world.parent.scansTheInviteOf(world.baby)
        world.parent.seesSavedConnections(3)
    }

    // spec: pairing/babysitter-as-fifth-parent-device
    @Test
    fun aBabyDeviceWithFourSavedParentDevicesPairsAFifthAndKeepsTheFour() {
        val world = worldWith(babySaved = 4, parentSaved = 0, pinned = true)
        val before = world.baby.savedSecretsNow()
        world.baby.setsUpNewDevice()
        world.baby.seesInvite()
        world.parent.scansTheInviteOf(world.baby)
        world.baby.seesSavedConnections(5)
        world.baby.seesSavedPairingsKept(before)
    }

    // spec: pairing/new-pairing-never-replaces-a-saved-one-failure
    @Test
    fun aBabyDeviceWithTenSavedParentDevicesShowsNoInviteAndKeepsAll() {
        val world = worldWith(babySaved = 10, parentSaved = 0, pinned = true)
        val before = world.baby.savedSecretsNow()
        world.baby.setsUpNewDevice()
        world.baby.seesNoInvite()
        world.baby.seesSavedConnections(10)
        world.baby.seesSavedPairingsKept(before)
    }

    // spec: device-setup/add-the-partner-s-phone
    @Test
    fun aBabyDeviceWithOneSavedParentDeviceAddsASecond() {
        val world = worldWith(babySaved = 1, parentSaved = 0)
        world.baby.setsUpNewDevice()
        world.baby.seesInvite()
        world.parent.scansTheInviteOf(world.baby)
        world.baby.seesSavedConnections(2)
    }

    // spec: pairing/forget-on-the-baby-unit
    @Test
    fun forgettingTheOnlyBabyPairingRestoresQuietMode() {
        val world = worldWith(babySaved = 1, parentSaved = 0)
        world.baby.hasQuietModeOn()

        world.baby.forgetsSavedConnection(0)

        world.baby.seesSavedConnections(0)
        world.baby.seesQuietModeRestored()
    }

    // spec: pairing/forget-one-parent-device
    @Test
    fun forgettingOneOfTwoParentPairingsKeepsTheOtherAndQuietMode() {
        val world = worldWith(babySaved = 2, parentSaved = 0)
        world.baby.hasQuietModeOn()

        world.baby.forgetsSavedConnection(0)

        world.baby.seesSavedConnections(1)
        world.baby.seesQuietModeStillOn()
    }

    // spec: pairing/forgetting-one-connection-leaves-the-others
    @Test
    fun forgettingOneParentConnectionLeavesTheOtherConnecting() {
        val world = worldWith(babySaved = 0, parentSaved = 2)
        world.parent.hasSavedConnectionsNamed("Nursery", "Grandma's")
        world.parent.starts()
        world.parent.stops()

        world.parent.forgetsSavedConnectionNamed("Grandma's")

        world.parent.seesSavedConnections(1)
        world.parent.connectsWithoutScan("Nursery")
    }
}
