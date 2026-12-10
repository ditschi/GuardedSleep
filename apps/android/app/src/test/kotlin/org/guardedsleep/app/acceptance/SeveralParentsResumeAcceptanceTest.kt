package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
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
 * `baby-hub-five-parents` slice 3: the baby app is killed in the night and resumes by itself. Only
 * the parents trusted tonight reopen; the one that never connected tonight stays Released.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SeveralParentsResumeAcceptanceTest {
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

    // spec: link-supervision/baby-app-killed-at-03-00-failure-guard
    @Test
    fun aKilledBabyAppReopensMumAndDadAndKeepsGrandmaReleased() {
        val night = Acceptance.withSeveralParents(tmp.newFolder("phones"), count = 3)
        world = night
        val (mum, dad, grandma) = night.parents

        // Grandma's phone dies and the baby starts the night afresh: only mum and dad connect.
        grandma.isKilled()
        night.baby.stops()
        night.baby.starts()
        // The pairing sessions ended on purpose; mum and dad tap Start again.
        listOf(mum, dad).forEach {
            it.stops()
            it.starts()
        }
        mum.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        dad.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        // Her join window is long over when the system kills the baby app.
        night.passes(8.minutes)

        night.baby.isKilled()
        night.baby.restarts()
        mum.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        dad.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)

        // Grandma's phone is back, but the baby opens no window for a link not trusted tonight.
        grandma.restarts()
        grandma.staysAwayFor(15.minutes)
        mum.sees(LinkPhase.CONNECTED)
        dad.sees(LinkPhase.CONNECTED)
        night.passes(30.seconds)
    }
}
