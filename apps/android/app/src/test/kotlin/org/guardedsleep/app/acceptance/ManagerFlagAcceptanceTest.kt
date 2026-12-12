package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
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
 * The manager permission of a saved parent device lives on the baby device only
 * (`parent-manager-role` slice 2): the first parent on an empty list gets it, the baby's parent
 * list switches it, also while monitoring, and forgetting a parent removes it.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ManagerFlagAcceptanceTest {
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

    // spec: parent-manager/first-parent-on-an-empty-list
    @Test
    fun theFirstParentSavedOnAnEmptyListIsAManagerAndTheSecondIsNot() {
        val world =
            Acceptance.withSeveralParents(tmp.newFolder("two"), count = 2).also {
                world = it
            }
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.seesManagerLabelOn("Dad's phone")
        world.baby.seesNoManagerLabelOn("Mum's phone")
    }

    // spec: parent-manager/last-manager-forgotten
    @Test
    fun aParentSavedNextToAnotherSavedParentIsNotAManager() {
        val world =
            Acceptance.babyWithSavedParentsAndConnected(tmp.newFolder("next"), otherParents = 1)
                .also { world = it }
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.seesNoManagerLabelOn("Dad's phone")
        world.baby.seesNoManagerLabelOn("Mum's phone")
    }

    // spec: parent-manager/grant-on-the-baby-device
    // spec: device-setup/switch-while-monitoring
    // spec: device-setup/label
    // spec: parent-manager/revoked-during-use-failure
    @Test
    fun theSwitchGrantsAndRevokesAtOnceWhileBothParentsKeepListening() {
        val world =
            Acceptance.withSeveralParents(tmp.newFolder("night"), count = 2).also {
                world = it
            }
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.parents[0].sees(LinkPhase.CONNECTED)
        world.parents[1].sees(LinkPhase.CONNECTED)

        world.baby.turnsOnManagerFor("Mum's phone")
        world.passes(5.seconds)
        world.baby.seesManagerLabelOn("Mum's phone")

        world.baby.turnsOffManagerFor("Dad's phone")
        world.passes(5.seconds)
        world.baby.seesNoManagerLabelOn("Dad's phone")
        world.parents[0].sees(LinkPhase.CONNECTED)
        world.parents[1].sees(LinkPhase.CONNECTED)
    }

    // spec: pairing/forget-removes-the-permission
    @Test
    fun forgettingAManagerLeavesNoPermissionBehind() {
        val world =
            Acceptance.withSavedConnections(tmp.newFolder("idle"), babySaved = 2, parentSaved = 0)
                .also { world = it }
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.baby.turnsOnManagerFor("Mum's phone")
        world.baby.seesManagerLabelOn("Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Mum's phone")

        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.hasStoredPairings(1)
        world.baby.seesNoManagerLabelOn("Dad's phone")
    }
}
