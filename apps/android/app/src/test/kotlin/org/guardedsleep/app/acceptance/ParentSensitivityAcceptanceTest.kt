package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.GateRelationUi
import org.guardedsleep.app.ui.model.GateRequestUi
import org.guardedsleep.app.ui.model.GateWarningUi
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The Android parent control of `parent-adjusts-sensitivity` (slice 11): the "Sensitivity" button,
 * pending, applied and failed, the warning chip, the own-setting statement, the relation to the
 * other parent and Undo, over TestPhones. Gates are given in dBFS, holds in seconds. The colours
 * and the Settings list are in `ParentSensitivityScreenTest`.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ParentSensitivityAcceptanceTest {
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

    /** One baby (own setting -40 dBFS, 5 s) and one connected, pinned parent. */
    private fun connected(): Acceptance =
        Acceptance.pairedAndConnected(tmp.newFolder("one")).also {
            world = it
            it.baby.movesTheThresholdSlider(-40.0)
            it.baby.choosesHold(5)
            it.passes(2.seconds)
        }

    /** The baby default is -40 dBFS and 5 s; Dad and Mum are both connected. */
    private fun withDadAndMum(): Acceptance =
        Acceptance.withSeveralParents(tmp.newFolder("two"), count = 2).also {
            world = it
            it.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
            it.baby.movesTheThresholdSlider(-40.0)
            it.baby.choosesHold(5)
            it.passes(2.seconds)
        }

    // spec: device-setup/control-on-the-monitoring-screen
    @Test
    fun aConnectedParentSeesTheSensitivityButton() {
        val world = connected()

        world.parent.seesTheSensitivityButton()
    }

    // spec: device-setup/not-while-disconnected
    @Test
    fun aDisconnectedParentHasNoButtonAndSendsNothing() {
        val world = connected()
        world.baby.stops()
        world.passes(5.seconds)

        world.parent.seesNoSensitivityButton()
        world.parent.changesItsOwnGate(-30.0, 10)
        world.passes(15.seconds)
        world.parent.seesSensitivityRequest(null)
    }

    // spec: audio-monitoring/legacy-unpinned-parent
    @Test
    fun anUnpinnedParentSeesADisabledButtonAndSendsNothing() {
        val world = Acceptance.pairedWithAnUnpinnedParent(tmp.newFolder("legacy")).also {
            this.world = it
            it.passes(2.seconds)
        }

        world.parent.seesTheSensitivityButtonDisabledForReconnect()
        world.parent.changesItsOwnGate(-30.0, 10)
        world.passes(2.seconds)
        world.parent.seesSensitivityRequest(null)
    }

    // spec: audio-monitoring/confirmed-by-the-status
    @Test
    fun theRequestIsPendingThenAppliedWhenTheStatusMatches() {
        val world = connected()

        world.parent.changesItsOwnGate(-30.0, 10)
        world.parent.seesSensitivityRequest(GateRequestUi.PENDING)
        world.passes(1.seconds)

        world.parent.seesSensitivityRequest(GateRequestUi.APPLIED)
        world.parent.seesSensitivityValues(-30.0, 10)
    }

    // spec: audio-monitoring/not-confirmed-failure
    @Test
    fun theRequestFailsWhenNoMatchingStatusComesWithin11Seconds() {
        val world = connected()
        world.baby.networkDown()
        world.parent.changesItsOwnGate(-30.0, 10)

        world.passes(10_900.milliseconds)
        world.parent.seesSensitivityRequest(GateRequestUi.PENDING)
        world.passes(200.milliseconds)

        world.parent.seesSensitivityRequest(GateRequestUi.FAILED)
        world.parent.seesSensitivityValues(-40.0, 5)
    }

    // spec: audio-monitoring/hold-warning
    @Test
    fun aHoldAbove10SecondsShowsTheLateAlertsChip() {
        val world = connected()

        world.parent.seesWarningForChoice(-40.0, 15, GateWarningUi.ALERTS_LATE)
    }

    // spec: audio-monitoring/no-warning-at-the-sensitive-end
    @Test
    fun theMostSensitiveEndShowsNoWarning() {
        val world = connected()

        world.parent.seesWarningForChoice(-55.0, 5, GateWarningUi.NONE)
        world.parent.changesItsOwnGate(-55.0, null)
        world.passes(1.seconds)
        world.parent.seesSensitivityWarning(GateWarningUi.NONE)
    }

    // spec: audio-monitoring/the-chip-stays-while-the-value-is-risky
    @Test
    fun theChipStaysWhileTheStatusIsRiskyAlsoAfterARestart() {
        val world = connected()
        world.parent.changesItsOwnGate(-20.0, 5)
        world.passes(1.seconds)
        world.parent.seesSensitivityWarning(GateWarningUi.MAY_NOT_HEAR_QUIET_CRYING)

        world.parent.stops()
        world.parent.restarts()
        world.parent.starts()
        world.passes(10.seconds)

        world.parent.seesSensitivityWarning(GateWarningUi.MAY_NOT_HEAR_QUIET_CRYING)
    }

    // spec: audio-monitoring/own-setting-statement
    @Test
    fun withTwoParentsTheControlStatesThatThisDeviceAlertsByItsOwnSetting() {
        val world = withDadAndMum()
        val (dad, _) = world.parents

        dad.seesTheOwnSettingStatement()
    }

    // spec: audio-monitoring/other-parent-is-less-sensitive
    @Test
    fun eachParentSeesTheOthersRelationAndNoValues() {
        val world = withDadAndMum()
        val (dad, mum) = world.parents

        dad.changesItsOwnGate(-30.0, 10)
        world.passes(2.seconds)

        mum.seesSensitivityRelation(GateRelationUi.LESS_SENSITIVE)
        dad.seesSensitivityRelation(GateRelationUi.MORE_SENSITIVE)
    }

    // spec: audio-monitoring/single-parent-shows-no-relation
    @Test
    fun aSingleParentSeesNoRelationLine() {
        val world = connected()

        world.parent.seesSensitivityRelation(null)
    }

    // spec: audio-monitoring/undo-after-a-change
    @Test
    fun undoSendsThePreviousValuesAndDisappears() {
        val world = connected()
        world.parent.changesItsOwnGate(-30.0, 10)
        world.passes(2.seconds)
        world.parent.seesSensitivityUndo()

        world.parent.undoesTheSensitivityChange()
        world.passes(2.seconds)

        world.parent.seesSensitivityValues(-40.0, 5)
        world.parent.seesSensitivityRequest(GateRequestUi.APPLIED)
        world.parent.seesSensitivityUndo(offered = false)
    }

    // spec: audio-monitoring/undo-after-the-baby-was-reset
    @Test
    fun undoIsGoneAfterTheBabyResetsAllParents() {
        val world = connected()
        world.parent.changesItsOwnGate(-30.0, 10)
        world.passes(2.seconds)
        world.parent.seesSensitivityUndo()

        world.baby.resetsAllParents()
        world.passes(2.seconds)

        world.parent.seesSensitivityUndo(offered = false)
    }
}
