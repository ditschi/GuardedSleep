package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentChipUi
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The baby's parent chip (`simplify-navigation` slice 5, `connection-status` "Baby
 * parent-monitoring state table"): it reads only the core link states of the parent links, so every
 * example moves time on the simulated devices and never asks a platform timer.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class BabyChipAcceptanceTest {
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

    private fun one() = Acceptance.pairedAndConnected(tmp.newFolder("one")).also { world = it }

    private fun two() =
        Acceptance.withSeveralParents(tmp.newFolder("two"), count = 2).also { world = it }

    // spec: connection-status/parent-listening

    // spec: connection-status/two-parents-listening
    @Test
    fun aVerifiedParentMakesTheChipGreen() {
        val world = one()
        world.passes(30.seconds)

        world.baby.sees(LinkPhase.CONNECTED)
        world.baby.seesParentChip(ParentChipUi.MONITORING)
    }

    // spec: connection-status/two-parents-listening
    @Test
    fun twoVerifiedParentsMakeTheChipGreen() {
        val world = two()
        world.passes(30.seconds)

        world.baby.seesParentChip(ParentChipUi.MONITORING)
    }

    // spec: connection-status/start-without-a-verified-parent

    // spec: connection-status/parent-never-arrives
    @Test
    fun aParentWhoNeverArrivesLeavesTheChipGrey() {
        // A baby device that saved a parent device which never turns up.
        val world =
            Acceptance.withSavedConnections(tmp.newFolder("never"), babySaved = 1, parentSaved = 0)
                .also { world = it }
        world.baby.starts()
        world.passes(10.minutes)

        world.baby.isMonitoring()
        world.baby.sees(LinkPhase.CONNECTING)
        // The kiosk frame follows the level: the cap before a first connection is the parent's.
        world.baby.seesLevel(3)

        world.baby.seesParentChip(ParentChipUi.WAITING)
    }

    // spec: connection-status/last-parent-reconnecting
    @Test
    fun theLastParentReconnectingBelowLevelTwoIsGrey() {
        val world = one()
        world.parent.isKilled()
        world.baby.eventuallySees(LinkPhase.RECONNECTING)
        world.passes(10.seconds)

        world.baby.seesParentChip(ParentChipUi.WAITING)
    }

    // spec: connection-status/last-parent-link-lost

    // spec: connection-status/last-parent-lost
    @Test
    fun theLastParentLostMakesTheChipOrange() {
        val world = one()
        world.parent.isKilled()
        world.passes(2.minutes)

        world.baby.seesLevelAtLeast(2)
        world.baby.seesParentChip(ParentChipUi.NOT_MONITORING)
    }

    // spec: connection-status/parent-stopped-on-purpose

    // The table row for a deliberate stop has no scenario of its own (design section 6).
    @Test
    fun theLastParentStoppingOnPurposeMakesTheChipOrange() {
        val world = one()
        world.parent.stops()
        world.passes(30.seconds)

        world.baby.sees(LinkPhase.PEER_STOPPED)
        world.baby.seesParentChip(ParentChipUi.NOT_MONITORING)
    }

    // spec: connection-status/one-of-two-parents-stops

    // spec: connection-status/best-link-drives-the-bar
    @Test
    fun oneOfTwoParentsStoppingKeepsTheChipGreen() {
        val world = two()
        val (_, mum) = world.parents
        mum.stops()
        world.passes(30.seconds)

        world.baby.seesParentChip(ParentChipUi.MONITORING)
    }

    // spec: connection-status/one-of-two-parents-drops

    // spec: connection-status/best-link-drives-the-bar
    @Test
    fun oneOfTwoParentsDroppingForTwoMinutesKeepsTheChipGreen() {
        val world = two()
        val (dad, _) = world.parents
        dad.isKilled()
        world.passes(2.minutes)

        world.baby.seesParentChip(ParentChipUi.MONITORING)
    }

    // spec: connection-status/last-parent-stops

    // The table row for the last of two links; design section 6.
    @Test
    fun theLastOfTwoParentsStoppingMakesTheChipOrange() {
        val world = two()
        val (dad, mum) = world.parents
        dad.stops()
        mum.stops()
        world.passes(30.seconds)

        world.baby.seesParentChip(ParentChipUi.NOT_MONITORING)
    }

    // spec: connection-status/stale-heartbeat

    // The stale heartbeat is the core leaving `connected`; no platform timer (design section 6).
    @Test
    fun aParentThatGoesSilentLeavesGreenThroughTheCoreStatesOnly() {
        val world = one()
        world.parent.networkDown()
        world.baby.eventuallySees(LinkPhase.RECONNECTING)
        world.baby.seesParentChip(ParentChipUi.WAITING)
        world.passes(2.minutes)

        world.baby.seesParentChip(ParentChipUi.NOT_MONITORING)
    }
}
