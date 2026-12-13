package org.guardedsleep.app.acceptance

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
 * The hold and audio tail choices of the Settings list (`noise-hold-and-audio-tail` slice 3), at
 * the DSL seam over [org.guardedsleep.app.fixtures.TestPhones].
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class NoiseSettingsAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        world = pairedAndConnectedWithMicrophone(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    // spec: audio-monitoring/short-hold-times-are-offered
    @Test
    fun aFreshBabyOffersHoldTimesFromOneSecondAndSelectsFive() {
        world.baby.seesHoldChoices(1, 2, 3, 5, 10, 15, selected = 5)
    }

    // spec: audio-monitoring/hold-of-1-second-shows-a-hint
    @Test
    fun aHoldOfOneSecondShowsTheMoreAlertsHintAndIsAccepted() {
        world.baby.seesMoreAlertsHint(false)
        world.baby.choosesHold(1)
        world.baby.seesHoldChoices(1, 2, 3, 5, 10, 15, selected = 1)
        world.baby.seesMoreAlertsHint(true)
        world.baby.choosesHold(2)
        world.baby.seesMoreAlertsHint(false)
    }

    // spec: audio-monitoring/audio-tail-choices-and-default
    @Test
    fun aFreshBabyOffersTheAudioTailChoicesAndSelectsFifteenSeconds() {
        world.baby.seesTailChoices(2, 5, 10, 15, 30, 60, selected = 15)
    }

    @Test
    fun aChosenAudioTailSurvivesARestart() {
        world.baby.choosesTail(30)
        world.baby.restarts()
        world.baby.starts()
        world.baby.seesTailChoices(2, 5, 10, 15, 30, 60, selected = 30)
    }

    // spec: device-setup/audio-tail-in-the-settings-list
    @Test
    fun theBabyShowsTheAudioTailAndTheParentDoesNot() {
        world.baby.seesTailChoices(2, 5, 10, 15, 30, 60, selected = 15)
        world.parent.seesNoTailSetting()
    }
}
