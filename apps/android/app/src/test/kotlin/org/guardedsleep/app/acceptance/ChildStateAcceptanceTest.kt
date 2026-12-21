package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The child state of `one-quiet-rule` on two parent devices (Anna and Ben) and one baby: going to
 * the child, then staying, and the screen-reader arming. The platform runs no timers; every
 * duration here is driver time through the core.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ChildStateAcceptanceTest {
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

    private fun annaAndBen(): Acceptance =
        Acceptance.withSeveralParents(tmp.newFolder("several"), count = 2).also {
            world = it
            it.passes(1.seconds)
        }

    // spec: parent-alerts/the-other-parent-device-is-unchanged-by-quiet
    @Test
    fun theOtherParentDeviceIsUnchangedByQuiet() {
        val world = annaAndBen()
        val (anna, ben) = world.parents

        anna.startsQuiet()
        world.passes(1.seconds)
        anna.seesQuietUntil(10.minutes - 1.seconds)
        ben.seesNoQuiet()
        ben.seesNoChildState()
    }

    // spec: parent-alerts/staying-from-the-state-card
    @Test
    fun stayingFromTheStateCardSilencesTheOtherParentAndAsksNothingAt17Minutes() {
        val world = annaAndBen()
        val (anna, ben) = world.parents

        anna.goesToTheChild()
        world.passes(1.seconds)
        anna.seesWithTheChildUntil(30.minutes - 1.seconds)
        ben.seesOtherParentWithTheChild()

        anna.staysWithTheChild()
        world.passes(1.seconds)
        anna.seesStayingWithTheChild()
        ben.seesOtherParentWithTheChild(staying = true)

        world.passes(17.minutes)
        anna.seesNoStillWithTheChildQuestion()
        anna.seesStayingWithTheChild()
    }

    // spec: parent-alerts/staying-with-a-screen-reader
    @Test
    fun aSecondActivationWithin5SecondsStartsStayingAndAfter6SecondsOnlyArmsAgain() {
        val world = annaAndBen()
        val (anna, ben) = world.parents

        anna.armsStaying()
        world.passes(4.seconds)
        anna.armsStaying()
        world.passes(1.seconds)
        anna.seesStayingWithTheChild()
        ben.seesOtherParentWithTheChild(staying = true)

        anna.leavesTheChild()
        world.passes(1.seconds)
        anna.seesNoChildState()

        anna.armsStaying()
        world.passes(6.seconds)
        anna.armsStaying()
        world.passes(1.seconds)
        anna.seesNoChildState()
    }
}
