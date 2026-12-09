package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Forgetting a parent device on the baby unit (`manage-saved-connections` slice 7, `device-setup`),
 * over TestPhones: the baby holds a made-up parent device (slot 1, never connected) and the parent
 * phone (slot 2, connected once monitoring runs).
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ForgetOnBabyAcceptanceTest {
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

    private fun idleBabyWithTwoParents() =
        Acceptance.withSavedConnections(tmp.newFolder("idle"), babySaved = 2, parentSaved = 0)
            .also {
                world = it
            }

    private fun monitoringBabyWithTwoParents() =
        Acceptance.babyWithSavedParentsAndConnected(tmp.newFolder("night"), otherParents = 1).also {
            world = it
        }

    private fun severalParents() =
        Acceptance.withSeveralParents(tmp.newFolder("several"), count = 2).also { world = it }

    /** The refused forget leaves both records, writes no marker and keeps the parent listening. */
    private fun assertConnectedParentStays(world: Acceptance) {
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Mum's phone")

        world.baby.seesSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.hasStoredPairings(2)
        world.baby.hasNoForgetMarker()
        world.baby.sees(LinkPhase.CONNECTED)
    }

    // spec: device-setup/forget-a-parent-while-the-baby-device-is-not-monitoring
    @Test
    fun forgettingParentBOnAStoppedBabyDeletesItsRecordAndKeepsParentA() {
        val world = idleBabyWithTwoParents()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.hasStoredPairings(2)

        world.baby.forgetsSavedConnectionNamed("Mum's phone")

        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.hasStoredPairings(1)
        world.baby.hasDeletedKeysOfSlots(2)
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    // spec: link-supervision/forget-b-while-a-keeps-listening
    @Test
    fun forgettingAParentThatIsNotConnectedWhileMonitoringKeepsTheConnectedOneListening() {
        val world = monitoringBabyWithTwoParents()
        world.baby.sees(LinkPhase.CONNECTED)
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Dad's phone")
        world.passes(60.seconds)

        world.baby.seesSavedConnectionsNamed("Mum's phone")
        world.baby.hasStoredPairings(1)
        world.baby.hasDeletedKeysOfSlots(1)
        world.baby.hasNoForgetMarker()
        world.baby.sees(LinkPhase.CONNECTED)
        world.parent.sees(LinkPhase.CONNECTED)
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    @Test
    fun aBabyThatIsStartingForgetsAParentThatHasNotConnected() {
        val world = idleBabyWithTwoParents()
        world.baby.starts()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Mum's phone")

        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.hasStoredPairings(1)
        world.baby.hasNoForgetMarker()
    }

    // spec: device-setup/connected-parent-cannot-be-forgotten
    // spec: link-supervision/connected-parent-is-not-dropped
    @Test
    fun aRefusedForgetOfTheConnectedParentWritesNoMarkerAndDeletesNothing() {
        val world = monitoringBabyWithTwoParents()
        world.baby.sees(LinkPhase.CONNECTED)

        assertConnectedParentStays(world)
    }

    // spec: device-setup/connected-parent-cannot-be-forgotten
    @Test
    fun aParentThatPausedItsAlertsIsStillConnectedAndStays() {
        val world = monitoringBabyWithTwoParents()
        world.parent.pauses(10.minutes)

        assertConnectedParentStays(world)
    }

    // spec: device-setup/forgotten-parent-can-no-longer-connect-failure
    // spec: link-supervision/forgotten-parent-can-no-longer-connect-failure
    @Test
    fun aParentForgottenWhileTheBabyMonitorsNeverConnectsAgain() {
        val world = severalParents()
        val (dad, mum) = world.parents
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        mum.stops()
        world.passes(5.seconds)

        world.baby.forgetsSavedConnectionNamed("Mum's phone")
        mum.starts()

        mum.staysNotConnectedFor(90.seconds)
        mum.seesCause(CauseHint.PEER_ABSENT)
        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.hasStoredPairings(1)
        world.baby.sees(LinkPhase.CONNECTED)
        dad.sees(LinkPhase.CONNECTED)
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    // spec: link-supervision/forget-b-recovering-while-a-listens
    @Test
    fun aParentThatIsRecoveringCanBeForgottenWhileTheOtherOneListens() {
        val world = severalParents()
        val (dad, mum) = world.parents
        mum.stops()
        world.passes(60.seconds)
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Mum's phone")
        world.passes(30.seconds)

        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.hasStoredPairings(1)
        world.baby.hasNoForgetMarker()
        world.baby.hasDeletedKeysOfSlots(2)
        dad.sees(LinkPhase.CONNECTED)
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    @Test
    fun aCrashAfterTheForgetMarkerIsCompletedAtTheNextStartBeforeTheHubRuns() {
        val world = monitoringBabyWithTwoParents()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamedAndDiesAfterTheForgetMarker("Dad's phone")

        world.baby.hasAForgetMarker()
        world.baby.hasStoredPairings(2)
        world.baby.restarts()
        world.baby.hasNoForgetMarker()
        world.baby.seesSavedConnectionsNamed("Mum's phone")
        world.baby.hasStoredPairings(1)
        world.baby.hasDeletedKeysOfSlots(1)
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    @Test
    fun aNewPairingInTheSameSlotAfterTheCrashIsNotTouchedByTheMarker() {
        val world = monitoringBabyWithTwoParents()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.forgetsSavedConnectionNamedAndDiesAfterTheForgetMarker("Dad's phone")
        world.baby.hasAForgetMarker()

        world.baby.getsANewPairingInTheSlotOf("Dad's phone")
        world.baby.restarts()

        world.baby.hasNoForgetMarker()
        world.baby.seesSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.hasStoredPairings(2)
        world.baby.hasDeletedKeysOfSlots()
    }

    // spec: device-setup/rename-on-the-baby-device
    @Test
    fun renamingTheConnectedParentOnTheBabyKeepsItListening() {
        val world = monitoringBabyWithTwoParents()
        world.baby.sees(LinkPhase.CONNECTED)

        world.baby.renamesSavedConnectionAt(1, "Mum's phone")
        world.passes(60.seconds)

        world.baby.seesSavedConnectionNamedAt(1, "Mum's phone")
        world.baby.sees(LinkPhase.CONNECTED)
        world.parent.sees(LinkPhase.CONNECTED)
    }

    // spec: device-setup/forgotten-parent-can-no-longer-connect-failure
    // spec: connection-status/baby-device-forgot-this-parent
    // The step the troubleshooter lists for the cause is a UI string: `ForgottenStatusTests`
    // asserts
    // it on the alert card; here the parent is only shown to end on the `peer_absent` cause.
    @Test
    fun aForgottenParentIsNeverAcceptedAndNeverShowsConnected() {
        val world = monitoringBabyWithTwoParents()
        world.baby.stops()
        world.parent.stops()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.forgetsSavedConnectionNamed("Mum's phone")
        world.baby.connectsWithoutScan("Dad's phone")

        world.parent.starts()

        world.parent.staysNotConnectedFor(90.seconds)
        world.baby.staysNotConnectedFor(1.seconds)
        world.parent.seesCause(CauseHint.PEER_ABSENT)
    }
}
