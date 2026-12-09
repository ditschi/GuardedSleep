package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Forgetting all connections (`manage-saved-connections` slice 8, `pairing`), over TestPhones: a
 * device that holds 2 saved parent devices and 3 saved baby devices is given away.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ForgetAllAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private var world: Acceptance? = null

    @After fun tearDown() = world?.close() ?: Unit

    private fun givenAway(device: Role, parentDevices: Int = 2, babyDevices: Int = 3) =
        Acceptance.withSavedConnectionsOfBothRoles(
                tmp.newFolder("away"),
                device,
                parentDevices,
                babyDevices,
            )
            .also { world = it }

    // spec: pairing/device-given-away
    @Test
    fun forgettingAllDeletesEveryRecordItsTempFileTheLegacyFileAndEveryKey() {
        val away = givenAway(Role.BABY)
        away.baby.seesPairingRecordFiles(5)
        away.baby.hasALegacyPairingFile()
        away.baby.hasInterruptedWrites()
        away.baby.hasQuietModeOn()
        away.baby.hasATurnServer()

        away.baby.forgetsAllConnections()

        away.baby.seesForgetAllSucceeded()
        away.baby.seesNoPairingFilesLeft()
        away.baby.seesAllKeysDeleted()
        away.baby.seesQuietModeRestored()
        away.baby.keepsItsTurnServer()
    }

    // spec: pairing/device-given-away
    @Test
    fun forgettingAllCancelsTheOpenInvite() {
        val away = givenAway(Role.BABY, parentDevices = 1, babyDevices = 1)
        away.baby.setsUpNewDevice()
        away.baby.seesInvite()

        away.baby.forgetsAllConnections()

        away.baby.seesForgetAllSucceeded()
        away.baby.seesNoInvite()
        away.baby.seesNoPairingFilesLeft()
    }

    // spec: pairing/device-given-away
    @Test
    fun forgettingAllEndsThePauseOfNoiseAlerts() {
        val away = givenAway(Role.PARENT)
        away.parent.hasSavedConnectionsNamed("Nursery", "Grandma's", "Cabin")
        away.parent.connectsWithoutScan("Nursery")
        away.parent.pauses(10.minutes)
        away.parent.stops()

        away.parent.forgetsAllConnections()

        away.parent.seesForgetAllSucceeded()
        away.parent.seesNoPause()
        away.parent.seesNoPairingFilesLeft()
    }

    // spec: pairing/unreadable-record-deleted-too-failure
    @Test
    fun aRecordThatCannotBeReadIsDeletedWithItsKey() {
        val away = givenAway(Role.BABY)
        away.baby.hasARecordThatCannotBeRead()

        away.baby.forgetsAllConnections()

        away.baby.seesForgetAllSucceeded()
        away.baby.seesNoPairingFilesLeft()
        away.baby.seesAllKeysDeleted()
    }

    // spec: pairing/deletion-that-fails-is-reported-failure
    @Test
    fun aFileThatCannotBeDeletedIsReportedAndNeverCalledSuccess() {
        val away = givenAway(Role.BABY)
        away.baby.hasAFileThatCannotBeDeleted()

        away.baby.forgetsAllConnections()

        away.baby.seesForgetAllFailed()
        // Every other record is gone; only the one that cannot be deleted remains. The failure copy
        // is asserted in ForgetAllConfirmationTests (aFailedForgetAllSaysSoAndStaysOpen).
        away.baby.seesPairingRecordFiles(1)
    }

    // The controller refuses while a session is active (requirement text, no scenario): Home is
    // unreachable then, so this guards a dialog opened before the session started.
    @Test
    fun aDeviceThatMonitorsForgetsNothing() {
        val night =
            Acceptance.babyWithSavedParentsAndConnected(tmp.newFolder("night"), otherParents = 1)
                .also { world = it }
        night.baby.sees(LinkPhase.CONNECTED)

        night.baby.forgetsAllConnections()

        night.baby.seesForgetAllFailed()
        night.baby.seesPairingRecordFiles(2)
        night.baby.hasStoredPairings(2)
        night.baby.sees(LinkPhase.CONNECTED)
    }
}
