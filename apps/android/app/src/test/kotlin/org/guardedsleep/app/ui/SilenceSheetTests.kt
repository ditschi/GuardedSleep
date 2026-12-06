@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.Manifest
import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.fixtures.BabyDevice
import org.guardedsleep.app.fixtures.TestPhones
import org.guardedsleep.app.fixtures.TestPhonesDriver
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.robolectric.Shadows.shadowOf

/**
 * The parent's silence sheet over a real phone pair: the baby's reported status travels through the
 * core, so the contract state is what a parent really gets.
 */
class SilenceSheetTests : ShotBase() {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var phones: TestPhones

    @Before
    fun setUp() {
        shadowOf(ApplicationProvider.getApplicationContext<Application>())
            .grantPermissions(Manifest.permission.RECORD_AUDIO)
        phones = TestPhones.create(tmp.newFolder("phones"))
        TestPhonesDriver(phones).pairAndConnect()
    }

    @After fun tearDown() = phones.close()

    /** The baby reports [shape]; the parent has it after the baby's next status. */
    private fun babyReports(
        device: BabyDevice = BabyDevice(),
        quiet: Boolean = false,
        access: Boolean = true,
    ) {
        phones.setBabyDevice(device)
        phones.setBabyDoNotDisturbAccess(access)
        phones.setBabyQuiet(quiet)
        phones.advance(15_000)
    }

    private fun ComposeUiTest.showParentScreen() = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(phones.parent, {}) }
        }
    }

    private fun silenceIs(expected: SilenceStatus) {
        val actual = phones.parent.parent.value.peer.silence
        check(actual == expected) { "the parent sees $actual, not $expected" }
    }

    private fun caveatShown(open: String) = runComposeUiTest {
        showParentScreen()
        onNodeWithTag(open).performClick()
        onNodeWithTag("sheet_silence_caveat").assertIsDisplayed()
        onNodeWithTag("sheet_silence_caveat")
            .assertTextEquals(str(R.string.native_ui_silence_alarms_still_ring))
        check(
            str(R.string.native_ui_silence_alarms_still_ring) ==
                "Alarm clocks and emergency alerts on it can still ring."
        )
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWhenTheBabyPhoneIsSilent() {
        babyReports(quiet = true)
        silenceIs(SilenceStatus.SILENT)
        caveatShown("parent_meta")
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWhenTheScreenMayLight() {
        babyReports(BabyDevice(doNotDisturbTotal = true))
        silenceIs(SilenceStatus.SCREEN_MAY_LIGHT)
        caveatShown("parent_banner_silence_action")
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWhenTheBabyPhoneMayBuzz() {
        babyReports(BabyDevice(ringer = BabyDevice.RingerMode.VIBRATE))
        silenceIs(SilenceStatus.MAY_BUZZ)
        caveatShown("parent_banner_silence_action")
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWhenTheBabyPhoneMayRing() {
        babyReports()
        silenceIs(SilenceStatus.MAY_RING)
        caveatShown("parent_banner_silence_action")
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWithoutDoNotDisturbAccess() {
        babyReports(access = false)
        silenceIs(SilenceStatus.NO_ACCESS)
        caveatShown("parent_banner_silence_action")
    }

    // spec: audio-monitoring/caveat-in-every-state
    @Test
    fun theCaveatIsShownWhenTheStatusIsUnknown() {
        babyReports(BabyDevice(ringer = BabyDevice.RingerMode.UNKNOWN))
        silenceIs(SilenceStatus.UNKNOWN)
        caveatShown("parent_meta")
    }

    private fun nextAlarmReads(minutes: Int, expected: String) = runComposeUiTest {
        babyReports(BabyDevice(nextAlarmMin = minutes))
        showParentScreen()
        onNodeWithTag("parent_banner_silence_action").performClick()
        onNodeWithTag("sheet_silence_next_alarm").assertTextEquals(expected)
    }

    // spec: audio-monitoring/next-alarm-shown
    @Test
    fun theNextAlarmIsWrittenInHoursAndMinutes() {
        nextAlarmReads(90, "Next alarm clock on it in 1 h 30 min")
    }

    // spec: audio-monitoring/next-alarm-shown
    @Test
    fun theNextAlarmIsWrittenInTheMinutesSentence() {
        nextAlarmReads(15, "Next alarm clock on it in 15 min")
    }

    // spec: audio-monitoring/next-alarm-shown
    @Test
    fun theNextAlarmIsWrittenInTheWholeHoursSentence() {
        nextAlarmReads(120, "Next alarm clock on it in 2 h")
    }

    // spec: audio-monitoring/next-alarm-shown
    @Test
    fun theNextAlarmIsWrittenInTheADaySentence() {
        nextAlarmReads(1440, "Next alarm clock on it in 24 h")
    }

    // spec: audio-monitoring/next-alarm-shown
    @Test
    fun theNextAlarmIsWrittenInTheNowSentence() {
        nextAlarmReads(0, "Next alarm clock on it in 0 min")
    }

    // spec: audio-monitoring/no-next-alarm
    @Test
    fun noNextAlarmGivesNoLine() = runComposeUiTest {
        babyReports()
        showParentScreen()
        onNodeWithTag("parent_banner_silence_action").performClick()
        onNodeWithTag("sheet_silence").assertIsDisplayed()
        onNodeWithTag("sheet_silence_next_alarm").assertDoesNotExist()
    }

    // spec: audio-monitoring/no-do-not-disturb-access-on-the-baby
    @Test
    fun aRequestIsPendingUpToTheWindowAndThenFailsWithTheManualHint() = runComposeUiTest {
        babyReports(access = false)
        showParentScreen()
        phones.parent.requestSilenceBaby()
        phones.advance(10_999)
        waitForIdle()
        onNodeWithTag("parent_banner_silence_action").performClick()
        onNodeWithTag("sheet_silence_pending")
            .assertTextEquals(str(R.string.native_ui_silence_pending))
        phones.advance(1)
        waitForIdle()
        onNodeWithTag("sheet_silence_failed")
            .assertTextEquals(str(R.string.native_ui_silence_failed))
        onNodeWithText(str(R.string.native_ui_silence_manual)).assertIsDisplayed()
    }

    // spec: audio-monitoring/parent-cannot-turn-quiet-mode-off
    @Test
    fun theSilenceSheetOffersNoWayToEndQuietMode() = runComposeUiTest {
        babyReports(quiet = true)
        silenceIs(SilenceStatus.SILENT)
        showParentScreen()
        onNodeWithTag("parent_meta").performClick()
        onNodeWithTag("sheet_silence_caveat").assertIsDisplayed()
        onNodeWithTag("sheet_silence_apply").assertDoesNotExist()
        onNodeWithTag("sheet_silence_apply_full").assertDoesNotExist()
        val offControls =
            onAllNodes(
                SemanticsMatcher("a silence control that ends quiet mode") { node ->
                    val tag = node.config.getOrNull(SemanticsProperties.TestTag).orEmpty()
                    tag.contains("silence") &&
                        Regex("off|stop|disable|end|cancel|undo").containsMatchIn(tag)
                }
            )
        offControls.assertCountEquals(0)
    }
}
