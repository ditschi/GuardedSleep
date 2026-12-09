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
 * over TestPhones: the baby holds parent A (a made-up device) and parent B (the parent phone).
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

    private fun assertNothingForgotten(world: Acceptance) {
        world.baby.triesToForgetEverySavedConnection()
        world.baby.seesSavedConnections(2)
        world.baby.hasStoredPairings(2)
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

    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test
    fun aBabyThatMonitorsForgetsNoParent() {
        val world = monitoringBabyWithTwoParents()
        world.baby.sees(LinkPhase.CONNECTED)

        assertNothingForgotten(world)
    }

    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test
    fun aBabyThatIsStartingForgetsNoParent() {
        val world = idleBabyWithTwoParents()
        world.baby.starts()

        assertNothingForgotten(world)
    }

    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test
    fun aBabyThatIsRecoveringForgetsNoParent() {
        val world = monitoringBabyWithTwoParents()
        world.baby.networkDown()
        world.baby.eventuallySees(LinkPhase.RECONNECTING)

        assertNothingForgotten(world)
    }

    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test
    fun aBabyWhoseParentPausedAlertsForgetsNoParent() {
        val world = monitoringBabyWithTwoParents()
        world.parent.pauses(10.minutes)

        assertNothingForgotten(world)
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
