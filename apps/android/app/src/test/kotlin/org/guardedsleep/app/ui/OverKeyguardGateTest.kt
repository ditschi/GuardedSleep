@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.LocalUnlockGate
import org.guardedsleep.app.ui.common.UnlockGate
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The unlock gate of the monitor over the lock screen (`lock-screen-status` "Every other action
 * asks for an unlock", design D3). A fake [UnlockGate] stands for the keyguard: while locked it
 * queues what it is asked, [FakeGate.unlock] runs the queue, [FakeGate.cancel] drops it. The gate
 * is independent of `LocalOverKeyguard`: the real one asks `KeyguardManager` at each call.
 */
class OverKeyguardGateTest : ShotBase() {
    private class FakeGate(var locked: Boolean = true) : UnlockGate {
        var requests = 0
        private val pending = mutableListOf<() -> Unit>()

        override fun request(action: () -> Unit) {
            if (!locked) return action()
            requests++
            pending += action
        }

        fun unlock() {
            locked = false
            pending.toList().also { pending.clear() }.forEach { it() }
        }

        fun cancel() = pending.clear()
    }

    private val minute = 60_000L
    private val settings = SettingsState(talkCoachSeen = true)

    /** The allowlist of design D3: Pause, End pause, Undo and the talk button. */
    private val allowlist =
        setOf(
            "alert_pause_button",
            "pause_end_button",
            "pause_undo_button",
            "parent_talk",
            "parent_talk_stop",
        )

    private fun ComposeUiTest.show(
        gate: FakeGate,
        overKeyguard: Boolean = true,
        content: @Composable () -> Unit,
    ) = setContent {
        CompositionLocalProvider(
            LocalUiEnv provides TestEnv,
            LocalOverKeyguard provides overKeyguard,
            LocalUnlockGate provides gate,
        ) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun monitor(
        parent: ParentMonitorState = ParentMonitorState(level = 0.3f),
        app: AppState = monitoringNursery,
    ) = FakeAppController(app, settings, parent.copy(link = Connected))

    /** An idle monitor with banners that carry buttons, and a running pause with its Undo. */
    private val walkStates: List<Pair<String, () -> FakeAppController>> =
        listOf(
            "idle with banners" to
                {
                    monitor(
                        ParentMonitorState(
                            peer =
                                PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
                            readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
                        )
                    )
                },
            "pause running" to
                {
                    monitor(
                        ParentMonitorState(
                            pause =
                                PauseUi(
                                    untilWallMs = WALL + 10 * minute,
                                    undoUntilWallMs = WALL + 5_000,
                                )
                        )
                    )
                },
        )

    /**
     * Default deny: every clickable node of [content] outside the allowlist asks for an unlock once
     * and changes nothing (no controller call, no new or removed clickable node) before it.
     */
    private fun walk(
        label: String,
        extraAllowed: Set<String?> = emptySet(),
        controller: () -> FakeAppController,
        content: @Composable (FakeAppController) -> Unit,
    ) {
        var count = 0
        runComposeUiTest {
            show(FakeGate()) { content(controller()) }
            count = onAllNodes(hasClickAction()).fetchSemanticsNodes().size
        }
        assertTrue("$label: no clickable node found", count > 0)
        for (i in 0 until count) {
            runComposeUiTest {
                val gate = FakeGate()
                val c = controller()
                show(gate) { content(c) }
                val before = onAllNodes(hasClickAction()).fetchSemanticsNodes().size
                val node = onAllNodes(hasClickAction())[i]
                val tag = node.fetchSemanticsNode().config.getOrNull(SemanticsProperties.TestTag)
                if (tag in allowlist || tag in extraAllowed) return@runComposeUiTest
                // The middle scrolls: a node below the fold of the small test screen must be
                // reached.
                runCatching { node.performScrollTo() }
                node.performClick()
                waitForIdle()
                assertEquals("$label: clicking #$i ($tag) asks to unlock", 1, gate.requests)
                assertTrue(
                    "$label: #$i ($tag) acted before the unlock: ${c.calls}",
                    c.calls.isEmpty(),
                )
                assertEquals(
                    "$label: #$i ($tag) changed the screen before the unlock",
                    before,
                    onAllNodes(hasClickAction()).fetchSemanticsNodes().size,
                )
            }
        }
    }

    // spec: lock-screen-status/settings-on-the-locked-parent-phone-failure
    @Test
    fun everyMonitorActionOutsideTheAllowlistAsksForAnUnlock() {
        for ((label, controller) in walkStates) {
            walk(label, controller = controller) { ParentMonitorScreen(it, {}) }
        }
    }

    // spec: lock-screen-status/settings-on-the-locked-parent-phone-failure
    @Test
    fun everyOverflowEntryAsksForAnUnlock() {
        // The sheet starts open, as it would after an unlock; the gate still holds each entry.
        walk(
            "overflow sheet",
            // The nodes behind the sheet scrim (meta line, dock) are walked in the states above;
            // a click on them here hits the scrim and dismisses the sheet.
            // The untagged scrim is centred under the sheet, so a click there never reaches it.
            extraAllowed = setOf("sheet_more", "parent_meta", "parent_listen", null),
            controller = { monitor(app = monitoringNursery.copy(autoStarted = true)) },
        ) {
            ParentMonitorScreen(it, {}, initialSheet = ParentSheet.MORE)
        }
    }

    // spec: lock-screen-status/stop-on-the-locked-parent-phone-failure
    @Test
    fun aCancelledUnlockLeavesMonitoringRunning() = runComposeUiTest {
        val gate = FakeGate()
        val c = monitor()
        show(gate) { ParentMonitorScreen(c, {}, initialSheet = ParentSheet.MORE) }
        onNodeWithTag("parent_stop").performClick()
        waitForIdle()
        assertEquals("Stop asks to unlock", 1, gate.requests)
        gate.cancel()
        waitForIdle()
        assertTrue("monitoring keeps running", c.appFlow.value.monitoring)
        assertTrue("nothing was stopped: ${c.calls}", c.calls.none { it.startsWith("stop") })
    }

    // spec: lock-screen-status/settings-on-the-locked-parent-phone-failure
    @Test
    fun settingsOpenOnlyAfterTheUnlock() = runComposeUiTest {
        val gate = FakeGate()
        var opened = 0
        show(gate) { ParentMonitorScreen(monitor(), { opened++ }) }
        onNodeWithTag("settings_gear").performClick()
        waitForIdle()
        assertEquals("Settings asks to unlock", 1, gate.requests)
        assertEquals("Settings stays closed before the unlock", 0, opened)
        gate.unlock()
        waitForIdle()
        assertEquals("Settings opens after the unlock", 1, opened)
    }

    // spec: lock-screen-status/settings-on-the-locked-parent-phone-failure
    @Test
    fun theMicrophoneStepAsksForAnUnlockBeforeTheSystemDialog() = runComposeUiTest {
        val gate = FakeGate()
        val c = monitor(ParentMonitorState(talkPermission = TalkPermission.NEEDED))
        show(gate) { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_talk_permission_allow").performClick()
        waitForIdle()
        assertEquals("the permission request asks to unlock first", 1, gate.requests)
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun aRenameDialogClosesWhenTheStateTurnsTrue() = runComposeUiTest {
        var over by mutableStateOf(false)
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides over,
                LocalUnlockGate provides FakeGate(locked = false),
            ) {
                GuardedSleepTheme(Theme.DARK) {
                    ParentMonitorScreen(
                        monitor(
                            app =
                                monitoringNursery.copy(
                                    connections =
                                        listOf(
                                            ConnectionUi(
                                                ConnectionId("1"),
                                                "Nursery",
                                                isDefault = false,
                                                selected = true,
                                            )
                                        )
                                )
                        ),
                        {},
                        initialSheet = ParentSheet.RENAME,
                    )
                }
            }
        }
        onNodeWithTag("rename_dialog_field").assertExists()
        over = true
        waitForIdle()
        onNodeWithTag("rename_dialog_field").assertDoesNotExist()
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun theOverflowSheetClosesWhenTheStateTurnsTrue() = runComposeUiTest {
        var over by mutableStateOf(false)
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides over,
                LocalUnlockGate provides FakeGate(locked = false),
            ) {
                GuardedSleepTheme(Theme.DARK) {
                    ParentMonitorScreen(monitor(), {}, initialSheet = ParentSheet.MORE)
                }
            }
        }
        onNodeWithTag("sheet_more").assertExists()
        over = true
        waitForIdle()
        onNodeWithTag("sheet_more").assertDoesNotExist()
    }

    /** Past the permission gate, which would otherwise sit before the monitor in the root. */
    private val rootApp = monitoringNursery.copy(permissionsIntroDone = true)

    private fun AndroidComposeUiTest<ComponentActivity>.showRoot(
        c: FakeAppController,
        away: () -> Unit = {},
        over: () -> Boolean = { true },
    ) = setContent {
        CompositionLocalProvider(
            LocalUiEnv provides TestEnv.copy(moveToBackground = away),
            LocalOverKeyguard provides over(),
            LocalUnlockGate provides FakeGate(locked = false),
        ) {
            GuardedSleepRoot(c)
        }
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun theMonitorWinsOverEveryOtherDestinationOverTheKeyguard() {
        val named = ConnectionUi(ConnectionId("1"), "Nursery", isDefault = false, selected = true)
        val cases: Map<String, FakeAppController> =
            mapOf(
                "name step" to
                    FakeAppController(
                        app = monitoringNursery.copy(parentConnections = listOf(named)),
                        parent = ParentMonitorState(link = Connected),
                        pairing = PairingState(PairingPhase.PAIRED),
                    ),
                "places full" to monitor(ParentMonitorState(placesFull = true)),
                "pairing flow" to
                    FakeAppController(
                        app = monitoringNursery,
                        parent = ParentMonitorState(link = Connected),
                        pairing = PairingState(PairingPhase.SCANNING),
                    ),
            )
        for ((label, c) in cases) {
            runAndroidComposeUiTest<ComponentActivity> {
                showRoot(c)
                onNodeWithTag("parent_monitor").assertExists()
                onNodeWithTag("pairing_name_step").assertDoesNotExist()
                assertTrue("$label: the monitor shows", c.calls.isEmpty())
            }
        }
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun theSettingsOverlayGivesWayToTheMonitorWhenTheStateTurnsTrue() =
        runAndroidComposeUiTest<ComponentActivity> {
            var over by mutableStateOf(false)
            showRoot(monitor(app = rootApp), over = { over })
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_title").assertExists()
            over = true
            waitForIdle()
            onNodeWithTag("settings_title").assertDoesNotExist()
            onNodeWithTag("parent_monitor").assertExists()
        }

    // spec: lock-screen-status/leaving-the-monitor-over-the-lock-screen
    @Test
    fun backMovesTheTaskToTheBackAndKeepsMonitoring() =
        runAndroidComposeUiTest<ComponentActivity> {
            var away = 0
            val c = monitor(app = rootApp)
            showRoot(c, away = { away++ })
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            waitForIdle()
            assertEquals(1, away)
            assertTrue(c.appFlow.value.monitoring)
        }
}
