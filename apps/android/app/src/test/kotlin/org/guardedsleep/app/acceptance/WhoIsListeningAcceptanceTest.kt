package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.OtherParentUi
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Who is listening (`baby-hub-five-parents` slice 7): the count of the baby's touch-wake screen,
 * the names after unlock and the other-parent line, with up to 5 saved parent devices and 2 places.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class WhoIsListeningAcceptanceTest {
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

    private fun severalParents(alsoSaved: Int = 0) =
        Acceptance.withSeveralParents(tmp.newFolder("several"), count = 2, alsoSaved = alsoSaved)
            .also { world = it }

    // spec: connection-status/count-on-touch-wake
    @Test
    fun touchWakeSaysTwoOfTwoAndNamesNoOne() {
        val world = severalParents()
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")
        world.passes(30.seconds)

        world.baby.seesParentDevicesConnected(2)
        world.baby.seesNoParentNamesOnTouchWake()
    }

    // spec: connection-status/one-of-two-connected
    @Test
    fun oneConnectedAndThreeMoreSavedSaysOneOfTwo() {
        val world = severalParents(alsoSaved = 3)
        val (_, mum) = world.parents
        mum.stops()
        world.passes(30.seconds)

        world.baby.seesParentDevicesConnected(1)
    }

    // spec: connection-status/dad-in-grace
    @Test
    fun aParentInGraceIsNotCounted() {
        val world = severalParents()
        val (dad, _) = world.parents
        dad.isKilled()
        world.passes(2.minutes)

        world.baby.seesParentDevicesConnected(1)
    }

    // spec: connection-status/adult-checks-the-baby-phone
    @Test
    fun withNobodyReachableTheBabyPhoneDoesNotSayConnected() {
        val world = severalParents()
        val (dad, mum) = world.parents
        dad.isKilled()
        mum.isKilled()
        world.passes(2.minutes)

        world.baby.sees(LinkPhase.RECONNECTING)
    }

    // spec: connection-status/names-after-unlock
    @Test
    fun afterUnlockTheConnectionListMarksWhoIsConnected() {
        val world = severalParents(alsoSaved = 1)
        world.baby.hasSavedConnectionsNamed("Gran's phone", "Dad's phone", "Mum's phone")
        val (_, mum) = world.parents
        mum.stops()
        world.passes(30.seconds)

        world.baby.seesConnectedMarkedOn("Dad's phone")
    }

    // spec: connection-status/five-saved-two-connected
    @Test
    fun withFiveSavedAndTwoConnectedMumsScreenSaysAnotherParentIsConnected() {
        val world = severalParents(alsoSaved = 3)
        val (_, mum) = world.parents
        world.passes(30.seconds)

        mum.seesOtherParentLine(OtherParentUi.CONNECTED)
    }

    // spec: connection-status/other-parent-leaves
    @Test
    fun whenTheOtherParentLeavesTheLineSaysNotConnectedAndTheBarStaysGreen() {
        val world = severalParents()
        val (dad, mum) = world.parents
        world.passes(30.seconds)

        dad.stops()
        world.passes(30.seconds)

        mum.seesOtherParentLine(OtherParentUi.ABSENT)
        mum.sees(LinkPhase.CONNECTED)
        mum.seesLevel(0)
    }

    // spec: connection-status/own-link-down
    @Test
    fun theLineIsHiddenWhileTheOwnLinkIsDown() {
        val world = severalParents()
        val (_, mum) = world.parents
        world.passes(30.seconds)

        mum.networkDown()
        world.passes(1.minutes)

        mum.seesNoOtherParentLine()
    }

    // spec: link-supervision/forget-b-recovering-while-a-listens
    // Q2: the first seat is the one the shared state follows; its forgotten runner must not drag
    // the baby's status down, whatever it reports later.
    @Test
    fun forgettingTheRecoveringFirstParentLeavesTheBabyConnectedWhenItTriesAgain() {
        val world = severalParents()
        val (dad, mum) = world.parents
        dad.stops()
        world.passes(60.seconds)
        world.baby.hasSavedConnectionsNamed("Dad's phone", "Mum's phone")

        world.baby.forgetsSavedConnectionNamed("Dad's phone")
        dad.starts()

        world.baby.staysConnectedFor(3.minutes)
        mum.sees(LinkPhase.CONNECTED)
    }
}
