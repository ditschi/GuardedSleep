package org.guardedsleep.app.acceptance

import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * `simplify-navigation` slice 1 (`device-setup`): the role choice, the default role and what a
 * start opens, over TestPhones. The default role follows the pairings; there is no "Ask every
 * time".
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class RoleChoiceAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private var world: Acceptance? = null

    @After fun tearDown() = world?.close() ?: Unit

    private fun fresh() = Acceptance.freshInstall(tmp.newFolder("fresh")).also { world = it }

    /** The parent phone holds one baby device and one parent device (its default role: parent). */
    private fun bothRoles() =
        Acceptance.withSavedConnectionsOfBothRoles(tmp.newFolder("both"), Role.PARENT, 1, 1).also {
            world = it
        }

    // spec: device-setup/first-start
    @Test
    fun theFirstStartShowsTheRoleChoice() {
        val app = fresh()
        app.parent.seesTheRoleChoice()
        app.baby.seesTheRoleChoice()
    }

    // spec: device-setup/cancelling-the-first-pairing
    // spec: device-setup/scanning-cancelled
    @Test
    fun cancellingTheFirstPairingReturnsToTheRoleChoiceAndStoresNoRole() {
        val app = fresh()
        app.parent.choosesTheRoleAndCancels()
        app.parent.seesTheRoleChoice()
        app.parent.restarts()
        app.parent.seesTheRoleChoice()
    }

    // spec: device-setup/last-pairing-forgotten
    @Test
    fun forgettingTheOnlyPairingAndRestartingShowsTheRoleChoice() {
        val app =
            Acceptance.withSavedConnections(tmp.newFolder("last"), babySaved = 0, parentSaved = 1)
                .also { world = it }
        app.parent.choosesDefaultRole(Role.PARENT)
        app.parent.forgetsSavedConnection(0)
        app.parent.restarts()
        app.parent.seesTheRoleChoice()
    }

    // spec: device-setup/start-without-a-default
    // spec: device-setup/returning-user
    @Test
    fun withBothRolesPairedTheNextStartOpensTheDefaultRoleWithoutAsking() {
        val app = bothRoles()
        app.parent.choosesDefaultRole(Role.BABY)
        app.parent.restarts()
        app.parent.seesItOpenedAs(Role.BABY)
        app.parent.seesDefaultRole(Role.BABY)
    }

    // spec: device-setup/second-start
    @Test
    fun aParentDefaultOpensTheParentRoleWithNothingStarted() {
        val app = bothRoles()
        app.parent.choosesDefaultRole(Role.PARENT)
        app.parent.restarts()
        app.parent.seesItOpenedAs(Role.PARENT)
    }

    // spec: device-setup/restart-during-monitoring
    @Test
    fun aRestartWhileTheBabyMonitorsResumesAsBabyWhateverTheDefault() {
        val app = Acceptance.pairedAndConnected(tmp.newFolder("running")).also { world = it }
        app.baby.choosesDefaultRole(Role.PARENT)
        app.baby.isKilled()
        app.baby.restarts()
        app.baby.seesItOpenedAs(Role.BABY)
        app.baby.seesDefaultRole(Role.PARENT)
    }

    // spec: device-setup/default-role-follows-the-forget
    @Test
    fun forgettingTheLastParentPairingMovesTheDefaultToBaby() {
        val app = bothRoles()
        app.parent.choosesDefaultRole(Role.PARENT)
        app.parent.forgetsSavedConnection(0)
        app.parent.seesDefaultRole(Role.BABY)
        app.parent.restarts()
        app.parent.seesItOpenedAs(Role.BABY)
    }

    // spec: device-setup/one-value-in-two-places
    @Test
    fun theAutomaticConnectionIsOneStoredValue() {
        val app =
            Acceptance.withSavedConnections(tmp.newFolder("auto"), babySaved = 0, parentSaved = 2)
                .also { world = it }
        app.parent.hasSavedConnectionsNamed("Nursery", "Grandma's")
        app.parent.marksAsAutomaticConnection("Grandma's")
        app.parent.seesAutomaticConnection("Grandma's")
        app.parent.restarts()
        app.parent.seesAutomaticConnection("Grandma's")
    }
}
