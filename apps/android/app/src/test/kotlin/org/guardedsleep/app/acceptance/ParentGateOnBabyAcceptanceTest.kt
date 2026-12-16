package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.GateReading
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The Android baby side of `parent-adjusts-sensitivity` (slice 10): per-parent lines and "Own
 * setting" chips, values per pairing across restarts, the debounced store write, "Reset all
 * parents" and forgetting a parent, over TestPhones with a baby and two parents (Dad, Mum). The
 * gates are given in dBFS, holds in seconds.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ParentGateOnBabyAcceptanceTest {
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

    /** The baby's own default is -40 dBFS and 5 s; both parents are connected. */
    private fun babyWithDadAndMum(): Acceptance =
        Acceptance.withSeveralParents(tmp.newFolder("several"), count = 2).also {
            world = it
            it.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
            it.baby.movesTheThresholdSlider(-40.0)
            it.baby.choosesHold(5)
            it.passes(1.seconds)
            it.baby.seesNoGateLines()
        }

    // spec: audio-monitoring/line-after-a-parent-s-change
    @Test
    fun aRemoteChangeShowsALineAndAnOwnSettingChipPerParent() {
        val world = babyWithDadAndMum()
        val (dad, mum) = world.parents

        dad.changesItsOwnGate(-30.0, 10)
        world.passes(1.seconds)
        mum.changesItsOwnGate(-50.0, 3)
        world.passes(1.seconds)

        world.baby.seesGateLine("Dad's phone", GateReading(-40.0, 5), GateReading(-30.0, 10))
        world.baby.seesGateLine("Mum's phone", GateReading(-40.0, 5), GateReading(-50.0, 3))
        world.baby.seesOwnSettingChip("Dad's phone")
        world.baby.seesOwnSettingChip("Mum's phone")
        world.baby.seesTheSliderAt(-40.0)
    }

    // spec: audio-monitoring/a-hold-value-without-a-choice
    @Test
    fun aHoldWithoutAChoiceShowsTheNearestChoiceAndKeepsTheExactValue() {
        val world = babyWithDadAndMum()

        world.baby.choosesHold(7)

        world.baby.seesHoldChoices(1, 2, 3, 5, 10, 15, selected = 5)
        world.baby.seesTheExactHold(7)
    }

    // spec: audio-monitoring/values-survive-a-restart
    @Test
    fun aRestartKeepsTheValuesAndTheLinePerPairing() {
        val world = babyWithDadAndMum()
        val (dad, _) = world.parents
        dad.changesItsOwnGate(-30.0, 10)
        world.passes(3.seconds)

        world.baby.stops()
        world.baby.restarts()
        world.baby.starts()
        world.passes(5.seconds)

        world.baby.seesGateValues("Dad's phone", -30.0, 10)
        world.baby.seesNoGateLines()
        world.baby.seesOwnSettingChip("Dad's phone")
        world.baby.seesNoOwnSettingChip("Mum's phone")
    }

    // spec: audio-monitoring/touching-the-controls-ends-the-lines
    // spec: audio-monitoring/own-setting-chip-stays-after-a-touch
    @Test
    fun touchingTheSliderEndsTheLinesButNotTheChips() {
        val world = babyWithDadAndMum()
        val (dad, _) = world.parents
        dad.changesItsOwnGate(-20.0, null)
        world.passes(1.seconds)
        world.baby.seesGateLine("Dad's phone", GateReading(-40.0, 5), GateReading(-20.0, 5))

        world.baby.movesTheThresholdSlider(-45.0)

        world.baby.seesNoGateLines()
        world.baby.seesOwnSettingChip("Dad's phone", risky = true)
        world.baby.seesTheSliderAsTheDefault()
    }

    // spec: audio-monitoring/chip-ends-with-the-reset
    @Test
    fun resetAllParentsClearsTheChipsAndEveryLinkFollowsTheDefault() {
        val world = babyWithDadAndMum()
        val (dad, mum) = world.parents
        dad.changesItsOwnGate(-20.0, 15)
        mum.changesItsOwnGate(-50.0, null)
        world.passes(2.seconds)
        world.baby.seesOwnSettingChip("Dad's phone", risky = true)
        world.baby.seesOwnSettingChip("Mum's phone")

        world.baby.resetsAllParents()
        world.passes(1.seconds)

        world.baby.seesNoOwnSettingChip("Dad's phone")
        world.baby.seesNoOwnSettingChip("Mum's phone")
        world.baby.seesNoGateLines()
        world.baby.stops()
        world.baby.restarts()
        world.baby.starts()
        world.baby.seesNoOwnSettingChip("Dad's phone")
    }

    // spec: audio-monitoring/store-write-lost
    @Test
    fun aWriteLostBeforeTheDebounceLeavesTheStoredValuesInUse() {
        val world = babyWithDadAndMum()
        val (dad, _) = world.parents
        dad.changesItsOwnGate(-30.0, 10)
        world.passes(500.milliseconds)
        world.baby.seesOwnSettingChip("Dad's phone")

        world.baby.isKilled()
        world.baby.restarts()
        world.baby.starts()
        world.passes(5.seconds)

        world.baby.seesNoOwnSettingChip("Dad's phone")
        world.baby.seesNoGateLines()
    }

    // spec: audio-monitoring/values-survive-a-restart
    @Test
    fun theStoreWriteIsDebouncedAboutTwoSecondsAfterTheLastChange() {
        val world = babyWithDadAndMum()
        val (dad, _) = world.parents
        dad.changesItsOwnGate(-30.0, 10)
        world.passes(1.seconds)
        dad.changesItsOwnGate(-35.0, 8)
        world.passes(3.seconds)

        world.baby.isKilled()
        world.baby.restarts()
        world.baby.starts()
        world.passes(5.seconds)

        world.baby.seesGateValues("Dad's phone", -35.0, 8)
        world.baby.seesOwnSettingChip("Dad's phone")
    }

    // spec: audio-monitoring/forgetting-a-parent-deletes-its-values
    @Test
    fun forgettingAParentDeletesItsStoredValues() {
        val world = babyWithDadAndMum()
        val (_, mum) = world.parents
        mum.changesItsOwnGate(-50.0, 3)
        world.passes(3.seconds)
        world.baby.seesOwnSettingChip("Mum's phone")
        mum.stops()
        world.passes(5.seconds)

        world.baby.forgetsSavedConnectionNamed("Mum's phone")
        world.baby.seesSavedConnectionsNamed("Dad's phone")
        world.baby.seesNoOwnSettingChip("Mum's phone")
        world.baby.stops()
        world.baby.restarts()
        world.baby.starts()

        world.baby.seesNoOwnSettingChip("Mum's phone")
        world.baby.seesNoGateLines()
    }

    // spec: audio-monitoring/forgetting-a-parent-deletes-its-values
    @Test
    fun aLaterPairingInTheSameSlotStartsWithTheDefault() {
        val world = babyWithDadAndMum()
        val (_, mum) = world.parents
        mum.changesItsOwnGate(-50.0, 3)
        world.passes(3.seconds)
        world.baby.seesOwnSettingChip("Mum's phone")
        world.baby.stops()

        world.baby.getsANewPairingInTheSlotOf("Mum's phone")
        world.baby.restarts()
        world.baby.starts()
        world.passes(5.seconds)

        world.baby.seesNoOwnSettingChip("Mum's phone")
    }

    // spec: device-setup/own-setting-chip-for-a-window
    // spec: device-setup/reset-all-parents-returns-the-window
    @Test
    fun aParentWindowRequestGivesTheChipAndTheResetTakesItBack() {
        val world = babyWithDadAndMum()
        val (dad, _) = world.parents
        dad.seesSensitivityWindow(20)

        dad.changesItsOwnWindow(45)
        world.passes(2.seconds)

        dad.seesSensitivityWindow(45)
        world.baby.seesOwnSettingChip("Dad's phone")

        world.baby.resetsAllParents()
        world.passes(2.seconds)

        world.baby.seesNoOwnSettingChip("Dad's phone")
        dad.seesSensitivityWindow(20)
    }
}
