@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.view.WindowManager
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState
import org.guardedsleep.app.ui.model.ReviewItem
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewState
import org.guardedsleep.app.ui.model.ReviewStats
import org.guardedsleep.app.ui.model.SoundGroup
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.DevSettingsSection
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The dev build's developer sound section (`spike-sound-classification`, slice 6). */
class DevSettingsSectionTest : ShotBase() {
    private class FakeDev(initial: DevSettingsState) : DevSettings {
        val flow = MutableStateFlow(initial)
        val calls = mutableListOf<String>()
        override val state: StateFlow<DevSettingsState>
            get() = flow

        override fun setClassify(on: Boolean) {
            calls += "classify=$on"
            flow.value = flow.value.copy(classify = on)
        }

        override fun setKeepAudio(on: Boolean) {
            calls += "keep=$on"
            flow.value = flow.value.copy(keepAudio = on)
        }

        override fun setKeepAwake(on: Boolean) {
            calls += "awake=$on"
            flow.value = flow.value.copy(keepAwake = on)
        }

        override fun export() {
            calls += "export"
        }

        override fun deleteAll() {
            calls += "delete"
        }

        val reviewFlow = MutableStateFlow(ReviewState())
        override val review: StateFlow<ReviewState>
            get() = reviewFlow

        override fun reviewOpen() {
            calls += "reviewOpen"
        }

        override fun reviewClose() {
            calls += "reviewClose"
        }

        override fun play(base: String) {
            calls += "play=$base"
        }

        override fun stopPlayback() {
            calls += "stop"
        }

        override fun label(base: String, label: ReviewLabel) {
            calls += "label=$base:$label"
            val now = reviewFlow.value
            val items = now.items.map { if (it.base == base) it.copy(label = label) else it }
            reviewFlow.value = now.copy(items = items)
        }
    }

    private fun androidx.compose.ui.test.ComposeUiTest.show(dev: DevSettings?) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            // The settings page scrolls, so the test does too.
            GuardedSleepTheme(Theme.DARK) { ScrollColumn { DevSettingsSection(dev) } }
        }
    }

    @Test
    fun bothSwitchesAreOffOnAFreshInstallAndToggleThroughTheContract() = runComposeUiTest {
        // spec: sound-classification/fresh-install-collects-nothing
        val dev = FakeDev(DevSettingsState(engineAvailable = true))
        show(dev)
        onNodeWithTag("dev_sound_classify").assertIsOff()
        onNodeWithTag("dev_sound_keep_audio").assertIsOff()
        onNodeWithTag("dev_sound_classify").performClick()
        onNodeWithTag("dev_sound_classify").assertIsOn()
        onNodeWithTag("dev_sound_keep_audio").performClick()
        onNodeWithTag("dev_sound_keep_audio").assertIsOn()
        onNodeWithTag("dev_sound_export").performClick()
        onNodeWithTag("dev_sound_delete").performClick()
        assertEquals(listOf("classify=true", "keep=true", "export", "delete"), dev.calls)
    }

    @Test
    fun withoutASoundEngineAModelMissingNoteShowsAndClassifyStaysOff() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState(engineAvailable = false))
        show(dev)
        onNodeWithTag("dev_sound_model_missing").assertIsDisplayed()
        onNodeWithTag("dev_sound_classify").performClick()
        assertEquals(emptyList<String>(), dev.calls)
    }

    @Test
    fun theCountsAreShown() = runComposeUiTest {
        show(FakeDev(DevSettingsState(engineAvailable = true, entryCount = 3, snippetCount = 2)))
        onNodeWithTag("dev_sound_counts").assertIsDisplayed()
    }

    private fun review(
        stats: ReviewStats = ReviewStats(),
        items: List<ReviewItem> = emptyList(),
        blocked: Boolean = false,
    ) = ReviewState(stats = stats, items = items, playBlocked = blocked)

    private fun item(
        base: String = "b1",
        group: SoundGroup = SoundGroup.MUSIC_TV,
        label: ReviewLabel? = null,
    ) = ReviewItem(base, 1_000, 18_900, true, group, label)

    private fun androidx.compose.ui.test.ComposeUiTest.openReview(dev: FakeDev) {
        show(dev)
        onNodeWithTag("dev_review_open").performClick()
    }

    // spec: sound-classification/review-screen-states-its-limit
    @Test
    fun theReviewOpensFromTheSectionStatesItsLimitAndGoesBack() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState(engineAvailable = true))
        openReview(dev)
        onNodeWithTag("dev_review_limit").assertIsDisplayed()
        onNodeWithTag("dev_review_plays_room").assertIsDisplayed()
        onNodeWithTag("dev_review_empty").assertIsDisplayed()
        onNodeWithTag("dev_review_back").performClick()
        onNodeWithTag("dev_sound_classify").assertIsDisplayed()
        assertEquals(listOf("reviewOpen", "reviewClose"), dev.calls)
    }

    // spec: sound-classification/stats-without-labels-carry-the-no-truth-caption
    @Test
    fun withoutLabelsTheNoTruthCaptionShowsAndNothingElse() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value =
            review(ReviewStats(snippets = 12, alerts = 12, alertsScoredNotChild = 5))
        openReview(dev)
        onNodeWithTag("dev_review_stat_no_truth").assertIsDisplayed()
        onNodeWithTag("dev_review_stat_held_back").assertDoesNotExist()
        onNodeWithTag("dev_review_stat_missed_child").assertDoesNotExist()
    }

    private fun androidx.compose.ui.test.ComposeUiTest.textOf(tag: String): String =
        onNodeWithTag(tag).fetchSemanticsNode().config[SemanticsProperties.Text].joinToString("") {
            it.text
        }

    // spec: sound-classification/fewer-than-30-labels-show-counts-only-failure
    @Test
    fun belowThirtyLabelsThereIsNoPercentageAndFromThirtyThereIs() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        val few =
            ReviewStats(snippets = 40, labelled = 29, childLabelled = 29, childScoredNotChild = 2)
        dev.reviewFlow.value = review(few)
        openReview(dev)
        assertFalse(textOf("dev_review_stat_missed_child").contains("%"))
        onNodeWithTag("dev_review_stat_few_labels").assertIsDisplayed()
        dev.reviewFlow.value = review(few.copy(labelled = 30, childLabelled = 30))
        waitForIdle()
        assertTrue(textOf("dev_review_stat_missed_child").contains("7 %"))
        onNodeWithTag("dev_review_stat_few_labels").assertDoesNotExist()
    }

    // spec: sound-classification/stats-show-missed-children-first
    @Test
    fun unsureIsShownSeparatelyAndTheMissedChildLineSaysRecordedLoudPeriodsOnly() =
        runComposeUiTest {
            val dev = FakeDev(DevSettingsState())
            dev.reviewFlow.value =
                review(
                    ReviewStats(
                        snippets = 9,
                        labelled = 5,
                        childLabelled = 5,
                        unsureLabelled = 1,
                        childScoredNotChild = 1,
                    )
                )
            openReview(dev)
            assertTrue(
                textOf("dev_review_stat_missed_child").contains("Recorded loud periods only")
            )
            onNodeWithTag("dev_review_stat_unsure").assertIsDisplayed()
        }

    private fun androidx.compose.ui.test.ComposeUiTest.tap(tag: String) {
        onNodeWithTag(tag).performScrollTo().performClick()
        waitForIdle()
    }

    private fun androidx.compose.ui.test.ComposeUiTest.assertListed(vararg bases: String) {
        for (b in listOf("b1", "b2", "b3")) {
            val node = onNodeWithTag("dev_review_item_$b")
            if (b in bases) node.assertExists() else node.assertDoesNotExist()
        }
    }

    // spec: sound-classification/playback-starts-only-on-a-tap-and-writes-no-file
    // spec: sound-classification/recording-shows-the-length-of-its-audio
    @Test
    fun everyRecordingHasItsOwnPlayRatingAndLength() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value = review(items = listOf(item("b1"), item("b2")))
        openReview(dev)
        assertTrue(textOf("dev_review_length_b2").contains("0:18"))
        tap("dev_review_play_b2")
        tap("dev_review_label_unsure_b1")
        assertEquals(listOf("reviewOpen", "play=b2", "label=b1:UNSURE"), dev.calls)
        onNodeWithTag("dev_review_label_unsure_b1").assertIsSelected()
        onNodeWithTag("dev_review_label_unsure_b2").assertIsNotSelected()
    }

    // spec: sound-classification/filters-combine-rating-and-group
    @Test
    fun theRatingAndTheGroupFilterApplyTogether() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value =
            review(
                items =
                    listOf(
                        item("b1"),
                        item("b2", label = ReviewLabel.CHILD),
                        item("b3", group = SoundGroup.BABY_CHILD),
                    )
            )
        openReview(dev)
        assertListed("b1", "b2", "b3")
        tap("dev_review_filter_not_rated")
        assertListed("b1", "b3")
        tap("dev_review_group_music_tv")
        assertListed("b1")
        tap("dev_review_filter_rated")
        assertListed("b2")
        tap("dev_review_group_baby_child")
        assertListed()
        onNodeWithTag("dev_review_empty").assertExists()
        onNodeWithTag("dev_review_group_door_knock").assertDoesNotExist()
    }

    // spec: sound-classification/a-wrong-rating-can-be-corrected
    @Test
    fun aRecordingStaysInPlaceAfterRatingUntilTheFilterIsChosenAgain() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value = review(items = listOf(item("b1"), item("b2")))
        openReview(dev)
        tap("dev_review_filter_not_rated")
        tap("dev_review_label_child_b1")
        assertListed("b1", "b2")
        tap("dev_review_label_not_child_b1")
        onNodeWithTag("dev_review_label_not_child_b1").assertIsSelected()
        tap("dev_review_filter_not_rated")
        assertListed("b2")
        tap("dev_review_filter_rated")
        assertListed("b1")
    }

    @Test
    fun aLongListIsShownInPages() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value = review(items = List(30) { item("r$it") })
        openReview(dev)
        onNodeWithTag("dev_review_item_r25").assertDoesNotExist()
        tap("dev_review_more")
        onNodeWithTag("dev_review_item_r29").assertExists()
        onNodeWithTag("dev_review_more").assertDoesNotExist()
    }

    // spec: sound-classification/playback-is-refused-while-monitoring-failure
    @Test
    fun whilePlaybackIsBlockedTheButtonIsOffAndTheReasonShows() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState())
        dev.reviewFlow.value = review(items = listOf(item()), blocked = true)
        openReview(dev)
        onNodeWithTag("dev_review_blocked").performScrollTo().assertIsDisplayed()
        onNodeWithTag("dev_review_play_b1").assertIsNotEnabled()
    }

    // spec: sound-classification/review-screen-blocks-screenshots
    @Test
    fun theReviewScreenSetsTheSecureFlagAndOffersNoShare() = runComposeUiTest {
        var activity: android.app.Activity? = null
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    activity = LocalContext.current.findActivity()
                    DevSettingsSection(FakeDev(DevSettingsState()))
                }
            }
        }
        val secure = WindowManager.LayoutParams.FLAG_SECURE
        assertEquals(0, activity!!.window.attributes.flags and secure)
        onNodeWithTag("dev_review_open").performClick()
        waitForIdle()
        assertEquals(secure, activity!!.window.attributes.flags and secure)
        onNodeWithTag("dev_review_back").performClick()
        waitForIdle()
        assertEquals(0, activity!!.window.attributes.flags and secure)
        val src =
            File("src/debug/kotlin/org/guardedsleep/app/ui/screens/DevReviewScreen.kt").readText() +
                File("src/debug/kotlin/org/guardedsleep/app/ui/screens/DevReviewList.kt").readText()
        for (banned in listOf("ACTION_SEND", "ShareCompat", "startActivity", "Intent(")) {
            assertFalse(banned, src.contains(banned))
        }
    }
}
