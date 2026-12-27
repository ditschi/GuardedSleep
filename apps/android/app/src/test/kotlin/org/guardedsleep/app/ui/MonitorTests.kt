@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * The calm parent monitor (`redesign-calm-ui` slice 3): the hero, the sound strip, the dock, the
 * tool row, the banner stack, the renames and the two alert screens on the shared template. One
 * test per scenario of the requirement it names.
 */
class MonitorTests : ShotBase() {
    private val monitoring = monitoringNursery

    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun connected(
        p: ParentMonitorState = ParentMonitorState(),
        settings: SettingsState = SettingsState(talkCoachSeen = true),
    ) = connectedMonitor(p, settings)

    private fun ComposeUiTest.headline(text: String) =
        onNodeWithTag("parent_headline").assert(hasText(text, substring = true))

    // ---- hero and strip (3.1, `audio-monitoring` "Parent monitoring screen") ---------------

    @Test
    fun allQuietSinceShowsWhileConnectedAndQuiet() = runComposeUiTest {
        val c = connected(ParentMonitorState(quietSinceWallMs = WALL - 3_600_000L))
        show { ParentMonitorScreen(c, {}) }
        headline(str(R.string.native_ui_parent_all_quiet))
        onNodeWithTag("parent_headline_since").assertIsDisplayed()
        onNodeWithTag("parent_strip_alert_line").assertIsDisplayed()
    }

    // spec: audio-monitoring/parent-sees-room-activity
    @Test
    fun roomActivityLineShowsWhileTheRoomIsActive() = runComposeUiTest {
        val c = connected(ParentMonitorState(roomActiveSinceWallMs = WALL - 120_000L))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("room_activity").assertIsDisplayed()
    }

    // spec: audio-monitoring/noise-alert-takes-precedence
    @Test
    fun aRunningNoiseAlertHidesTheRoomActivityLine() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    noiseAlertActive = true,
                    noiseSinceWallMs = WALL - 5_000L,
                    roomActiveSinceWallMs = WALL - 120_000L,
                )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("room_activity").assertDoesNotExist()
    }

    // spec: audio-monitoring/baby-shows-nothing
    @Test
    fun theBabyScreenNeverShowsRoomActivity() = runComposeUiTest {
        // The baby hears loud sound; its screen still has no room-activity line.
        val c =
            FakeAppController(
                app = BabyApp,
                baby = BabyMonitorState(link = Connected, micLevel = 0.5f),
            )
        show { BabyMonitorScreen(c, onSettings = {}) }
        onNodeWithTag("room_activity").assertDoesNotExist()
    }

    @Test
    fun heroSaysHowLongTheMonitorHasBeenWatching() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    quietSinceWallMs = WALL - 60_000L,
                    monitoringSinceElapsedMs = ELAPSED - 87 * 60_000L,
                )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_hero_sub")
            .assert(hasText("1 h", substring = true).or(hasText("87", substring = true)))
    }

    @Test
    fun noAllQuietAfterARecoveryWithAnIncompleteReport() = runComposeUiTest {
        // The model keeps quietSinceWallMs null until the report covers the whole outage.
        val c = connected(ParentMonitorState(quietSinceWallMs = null))
        show { ParentMonitorScreen(c, {}) }
        headline(str(R.string.native_ui_parent_monitoring_now))
    }

    @Test
    fun microphoneSilentShowsNoAllQuietAndTheStripSaysNoSoundComesIn() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    quietSinceWallMs = WALL - 3_600_000L,
                    peer = PeerStatusUi(micSilent = true),
                )
            )
        show { ParentMonitorScreen(c, {}) }
        headline(str(R.string.native_ui_monitor_cant_hear))
        onNodeWithTag("parent_strip_note")
            .assert(hasText(str(R.string.native_ui_monitor_mic_silent_strip)))
        onNodeWithTag("parent_banner_mic_silent").assertIsDisplayed()
        onNodeWithTag("parent_headline")
            .assert(
                SemanticsMatcher("no All quiet") { n ->
                    n.config.getOrNull(SemanticsProperties.Text)?.none {
                        it.text.contains("quiet", true)
                    } == true
                }
            )
    }

    // spec: audio-monitoring/heartbeat-without-a-level
    // spec: audio-monitoring/unknown-level-is-not-all-quiet
    @Test
    fun anUnknownLevelShowsTheNoSoundStripAndNoAllQuiet() = runComposeUiTest {
        val c =
            connected(ParentMonitorState(levelKnown = false, quietSinceWallMs = WALL - 3_600_000L))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_strip_note").assertIsDisplayed()
        onNodeWithTag("parent_strip_alert_line").assertDoesNotExist()
        onNodeWithTag("parent_headline")
            .assert(
                SemanticsMatcher("no All quiet") { n ->
                    n.config.getOrNull(SemanticsProperties.Text)?.none {
                        it.text.contains("quiet", true)
                    } == true
                }
            )
    }

    @Test
    fun stoppedBabyAndDisconnectedShowNoAllQuiet() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent =
                    ParentMonitorState(
                        link = link(LinkPhase.PEER_STOPPED, agoMs = 30_000),
                        quietSinceWallMs = WALL,
                    ),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_headline")
            .assert(
                SemanticsMatcher("no All quiet") { n ->
                    n.config.getOrNull(SemanticsProperties.Text)?.none {
                        it.text.startsWith("All quiet")
                    } == true
                }
            )
        onNodeWithTag("parent_strip_note").assert(hasText(str(R.string.native_ui_monitor_no_sound)))
    }

    @Test
    fun theStripIsFlatWithNoSoundComingInWhileNotConnected() = runComposeUiTest {
        val c = disconnectedParent(monitoring)
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_strip_note").assert(hasText(str(R.string.native_ui_monitor_no_sound)))
        onNodeWithTag("parent_strip_alert_line").assertDoesNotExist()
    }

    // ---- dock (3.2) -----------------------------------------------------------------------

    @Test
    fun theDockOffersListenTalkAndQuietAtLeast72dpHighAndTheBarOffersMore() = runComposeUiTest {
        val c = connected()
        show { ParentMonitorScreen(c, {}) }
        val more = onNodeWithTag("parent_overflow").assertIsDisplayed().getUnclippedBoundsInRoot()
        assertTrue(more.bottom - more.top >= 48.dp)
        listOf("parent_talk", "alert_pause_button").forEach {
            val h =
                onNodeWithTag(it).assertIsDisplayed().getUnclippedBoundsInRoot().let { b ->
                    b.bottom - b.top
                }
            assertTrue("$it is $h high", h >= 72.dp)
        }
        val listen = onNodeWithTag("parent_listen").assertIsDisplayed().getUnclippedBoundsInRoot()
        assertTrue(listen.bottom - listen.top >= 72.dp)
    }

    @Test
    fun listenIsUnavailableWhileNotConnectedAndSaysWhy() = runComposeUiTest {
        val c = disconnectedParent(monitoring)
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen")
            .assertIsNotEnabled()
            .assert(hasText(str(R.string.native_ui_listen_disabled)))
        onNodeWithTag("parent_listen").assert(hasText(str(R.string.native_ui_listen_disabled_sub)))
    }

    @Test
    fun theTalkStatusLineIsAStatusNotADisabledButton() = runComposeUiTest {
        val c = connected(ParentMonitorState(talk = TalkUi.Talking(ELAPSED + 20_000)))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_talk_listening_paused")
            .assertIsDisplayed()
            .assert(hasText(str(R.string.native_ui_talk_paused_listening)))
        // No live region: nothing is spoken into the open microphone.
        onNodeWithTag("parent_talk_listening_paused")
            .assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.LiveRegion))
    }

    @Test
    fun talkAgainAtShowsTheTimeAsAFullContrastStatusSlot() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    talk = TalkUi.Unavailable(TalkUnavailable.COOLDOWN, ELAPSED + 60_000L),
                    talkEnd = TalkEnd.LIMIT,
                )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_talk").assert(hasText(str(R.string.native_ui_talk_again)))
        onNodeWithTag("parent_talk")
            .assert(hasText("02:15", substring = true).or(hasText("2:15", substring = true)))
    }

    @Test
    fun theDockLabelsNeverWrap() = runComposeUiTest {
        val c = connected()
        RuntimeEnvironment.setQualifiers("+de")
        try {
            show { ParentMonitorScreen(c, {}) }
            // The German tile says "Ruhe"; the full label stays the accessibility label.
            onNode(
                    hasText("Ruhe") and hasAnyAncestor(hasTestTag("alert_pause_button")),
                    useUnmergedTree = true,
                )
                .assertExists()
            onNodeWithTag("alert_pause_button").assertIsDisplayed()
            onNodeWithTag("alert_pause_button")
                .assertContentDescriptionContains("Ruhe", substring = true, ignoreCase = true)
        } finally {
            RuntimeEnvironment.setQualifiers("+en")
        }
    }

    // spec: connection-status/prompt-as-heads-up-and-card
    // spec: connection-status/stop-monitoring-from-the-prompt
    @Test
    fun theConnectionQuestionIsACardWithTheHeadlineAndStopsWithoutConfirmation() =
        runComposeUiTest {
            val c =
                FakeAppController(
                    app = monitoring,
                    parent =
                        ParentMonitorState(
                            link = link(LinkPhase.CONNECTING, 1),
                            connectionPrompt = true,
                        ),
                )
            show { ParentMonitorScreen(c, {}) }
            onNode(
                    hasText(str(R.string.native_notif_prompt_title)) and
                        hasAnyAncestor(hasTestTag("parent_connection_prompt")),
                    useUnmergedTree = true,
                )
                .assertExists()
            onNodeWithTag("parent_prompt_stop").performClick()
            assertTrue(c.calls.contains("stopMonitoring"))
            onNodeWithTag("dialog_stop_confirm").assertDoesNotExist()
        }

    // spec: connection-status/hint-with-the-prompt
    @Test
    fun thePromptCardAlsoSendsTheParentToTheBabyDevice() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent =
                    ParentMonitorState(
                        link = link(LinkPhase.CONNECTING, 1),
                        connectionPrompt = true,
                    ),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_prompt_baby_hint")
            .assertTextEquals(
                "It keeps trying by itself. If it stays disconnected: on the baby device, open " +
                    "Parent devices; if this device shows Allow there, tap it."
            )
    }

    // spec: connection-status/no-hint-before-the-prompt
    @Test
    fun beforeThePromptThereIsNoHintToTheBabyDevice() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent = ParentMonitorState(link = link(LinkPhase.CONNECTING, 1)),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_prompt_baby_hint").assertDoesNotExist()
    }
}
