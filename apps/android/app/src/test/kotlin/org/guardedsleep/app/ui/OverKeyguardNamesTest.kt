@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * Over the lock screen no text node holds a name (`lock-screen-status` "No names over the lock
 * screen"); unlocked, the names show as before. The connection is "Nursery", the parent device
 * "Mom's Pixel", the baby device "Crib phone".
 */
class OverKeyguardNamesTest : ShotBase() {
    private val names = listOf("Nursery", "Mom's Pixel", "Crib phone")

    private val settings = SettingsState(talkCoachSeen = true, deviceName = "Mom's Pixel")

    private fun controller() =
        connectedMonitor(
            ParentMonitorState(level = 0.3f, peer = PeerStatusUi(batteryPct = 64)),
            settings,
        )

    private fun ComposeUiTest.show(overKeyguard: Boolean, content: @Composable () -> Unit) =
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides overKeyguard,
            ) {
                GuardedSleepTheme(Theme.DARK, content = content)
            }
        }

    /** Every text, editable text and content description in the unmerged tree. */
    private fun ComposeUiTest.allTexts(): List<String> {
        val out = mutableListOf<String>()
        fun walk(n: SemanticsNode) {
            n.config.getOrNull(SemanticsProperties.Text)?.forEach { out += it.text }
            n.config.getOrNull(SemanticsProperties.EditableText)?.let { out += it.text }
            n.config.getOrNull(SemanticsProperties.ContentDescription)?.let { out += it }
            n.children.forEach(::walk)
        }
        walk(onRoot(useUnmergedTree = true).fetchSemanticsNode())
        return out
    }

    private fun ComposeUiTest.assertNoNames(where: String) {
        val texts = allTexts()
        for (name in names) {
            assertTrue(
                "$where shows \"$name\": ${texts.filter { name in it }}",
                texts.none { name in it },
            )
        }
    }

    /** The status nodes: connection state word, noise meter and baby battery. */
    private fun ComposeUiTest.statusNodes(): List<String> =
        listOf("parent_bar", "parent_meter", "parent_bar_battery").map { tag ->
            val n = onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
            val state = n.config.getOrNull(SemanticsProperties.StateDescription).orEmpty()
            val texts =
                n.config.getOrNull(SemanticsProperties.Text)?.joinToString { it.text }.orEmpty()
            val described =
                n.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString().orEmpty()
            // The bar's headline carries the name by design; for the bar compare the state word.
            if (tag == "parent_bar") state else "$state|$texts|$described"
        }

    private fun statusNodesWith(overKeyguard: Boolean): List<String> {
        var out = emptyList<String>()
        runComposeUiTest {
            show(overKeyguard) { ParentMonitorScreen(controller(), {}) }
            out = statusNodes()
        }
        return out
    }

    // spec: lock-screen-status/same-status-lines-as-unlocked
    @Test
    fun theStatusLinesMatchTheUnlockedMonitorWithANeutralMonitoredLine() {
        assertEquals(statusNodesWith(false), statusNodesWith(true))
        runComposeUiTest {
            show(true) { ParentMonitorScreen(controller(), {}) }
            onNodeWithTag("monitor_monitored_name")
                .assertTextContains(
                    RuntimeEnvironment.getApplication()
                        .getString(R.string.native_ui_common_baby_unit_default),
                    substring = true,
                )
        }
    }

    // spec: lock-screen-status/named-pairings-stay-hidden-while-locked-failure
    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheMonitorHoldsAName() = runComposeUiTest {
        show(true) { ParentMonitorScreen(controller(), {}) }
        assertNoNames("the monitor")
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheMonitorWithItsStatusBarHoldsAName() = runComposeUiTest {
        show(true) { WithStatusBar(controller()) { ParentMonitorScreen(controller(), {}) } }
        assertNoNames("the monitor with the status bar")
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheNoiseAlertScreenHoldsAName() = runComposeUiTest {
        val c = controller()
        c.parentFlow.value = c.parentFlow.value.copy(noiseAlertActive = true)
        show(true) { NoiseAlertScreen(c) {} }
        assertNoNames("the noise alert")
    }

    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheLinkAlarmScreenHoldsAName() = runComposeUiTest {
        show(true) { LinkAlarmScreen(controller(), {}) }
        assertNoNames("the link alarm")
    }

    // spec: lock-screen-status/names-return-after-an-unlock
    @Test
    fun theNamesShowAgainWhenNotOverTheKeyguard() = runComposeUiTest {
        show(false) { ParentMonitorScreen(controller(), {}) }
        onNodeWithTag("monitor_monitored_name").assertTextContains("Nursery", substring = true)
    }
}
