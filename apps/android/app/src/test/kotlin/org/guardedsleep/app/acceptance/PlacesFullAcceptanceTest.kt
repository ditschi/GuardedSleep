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
 * `baby-hub-five-parents` slice 4: mum and dad listen, the join window is over, mum lets another
 * parent device join (a rejoin window of 2 minutes), grandma's phone starts inside it and is told
 * that she is not listening. Three parent phones, one baby.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class PlacesFullAcceptanceTest {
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

    /**
     * Mum and dad connected, the join window long over, grandma's phone ready. Her start comes in
     * the rejoin window that mum opens, so the baby device answers and refuses her.
     */
    private fun nightWithTwoListening(): Acceptance {
        val night = Acceptance.withSeveralParents(tmp.newFolder("phones"), count = 3)
        world = night
        val (mum, dad, grandma) = night.parents
        grandma.stops()
        night.baby.stops()
        night.baby.starts()
        listOf(mum, dad).forEach {
            it.stops()
            it.starts()
        }
        mum.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        dad.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes)
        night.passes(5.minutes)
        mum.letsAnotherParentJoin()
        return night
    }

    // spec: link-supervision/grandma-stays-on-home
    // spec: connection-status/grandma-is-told-she-is-not-listening
    // spec: connection-status/after-ok
    // spec: connection-status/never-looks-monitored-failure
    @Test
    fun grandmaIsToldTheNoticeStaysUntilOkAndHomeFollows() {
        val night = nightWithTwoListening()
        val (mum, dad, grandma) = night.parents

        grandma.starts()
        grandma.eventuallySeesPlacesFullNotice()
        grandma.isNotMonitoring()
        grandma.seesPlacesFullNotification()
        // The notice waits for her: nothing ends it by itself, and nothing shows monitoring.
        night.passes(10.minutes)
        grandma.seesPlacesFullNotice()
        grandma.isNotMonitoring()
        grandma.seesPlacesFullNotification()
        // Mum and dad are untouched.
        mum.sees(LinkPhase.CONNECTED)
        dad.sees(LinkPhase.CONNECTED)

        grandma.acknowledgesPlacesFull()
        grandma.seesNoPlacesFullNotice()
        grandma.seesNoPlacesFullNotification()
        grandma.isNotMonitoring()
        grandma.hasNoAlarm()
    }

    // spec: link-supervision/grandma-s-app-killed-on-the-notice-failure-guard
    // spec: connection-status/grandma-missed-the-start
    @Test
    fun theRemindersEndOnTheNoticeAndAKillOnTheNoticeDoesNotResumeMonitoring() {
        val night = nightWithTwoListening()
        val (_, _, grandma) = night.parents

        grandma.starts()
        grandma.eventuallySeesPlacesFullNotice()
        // No reminder tone, no "Not monitoring" notification, and no later tone either.
        grandma.seesNoNotConnectedNotification()
        val tones = grandma.chainTonesHeard()
        night.passes(10.minutes)
        grandma.seesNoNotConnectedNotification()
        check(grandma.chainTonesHeard() == tones) { "a reminder tone sounded after the notice" }

        grandma.isKilled()
        grandma.restarts()
        grandma.isNotMonitoring()
        grandma.staysAwayFor(1.minutes + 30.seconds)
        grandma.isNotMonitoring()
    }
}
