package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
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
 * `baby-parent-devices-list` slice 4: the unlocked baby unit names every connected parent device by
 * the name saved on the baby unit (two-device harness, host core). Place 1 is Mum's phone, place 2
 * Dad's phone.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ConnectedNamesAcceptanceTest {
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

    private fun night(listening: Int): Acceptance {
        val night = Acceptance.withSeveralParents(tmp.newFolder("phones"), count = 2)
        world = night
        night.baby.hasSavedConnectionsNamed("Mum's phone", "Dad's phone")
        night.parents.drop(listening).forEach { it.stops() }
        night.baby.stops()
        night.baby.starts()
        night.parents.take(listening).forEach {
            it.stops()
            it.starts()
        }
        night.parents.take(listening).forEach {
            it.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        }
        return night
    }

    // spec: pairing/every-connected-name
    @Test
    fun everyConnectedNameShowsAndADroppedParentLeavesTheLine() {
        val night = night(listening = 2)
        night.passes(1.minutes)
        night.baby.seesConnectedParentNames("Mum's phone", "Dad's phone")
        night.parents[1].isKilled()
        night.passes(10.minutes)
        night.baby.seesConnectedParentNames("Mum's phone")
    }

    // spec: pairing/nobody-connected
    @Test
    fun nobodyConnectedNamesNoOne() {
        val night = night(listening = 0)
        night.passes(1.minutes)
        night.baby.seesNoConnectedParentDevice()
    }
}
