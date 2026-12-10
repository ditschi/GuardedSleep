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
 * `baby-hub-five-parents`, rejoin: the join window is over with mum connected; a place is free but
 * grandma's link stays closed until mum, or the unlocked baby device, opens it for a rejoin window.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LetAnotherJoinAcceptanceTest {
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

    /** Mum connected, the join window long over, grandma's phone ready and not started. */
    private fun nightWithMumListening(): Acceptance {
        val night = Acceptance.withSeveralParents(tmp.newFolder("phones"), count = 2)
        world = night
        val (mum, grandma) = night.parents
        grandma.stops()
        night.baby.stops()
        night.baby.starts()
        mum.stops()
        mum.starts()
        mum.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        night.passes(5.minutes)
        return night
    }

    // spec: link-supervision/mum-lets-grandma-join
    @Test
    fun mumLetsGrandmaJoin() {
        val night = nightWithMumListening()
        val (mum, grandma) = night.parents

        mum.letsAnotherParentJoin()
        grandma.starts()
        grandma.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        mum.sees(LinkPhase.CONNECTED)
    }

    // spec: link-supervision/join-from-the-baby-device
    @Test
    fun theBabyDeviceOpensAWindowToo() {
        val night = nightWithMumListening()
        val (mum, grandma) = night.parents

        night.baby.letsAnotherParentJoin()
        grandma.starts()
        grandma.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        mum.sees(LinkPhase.CONNECTED)
    }
}
