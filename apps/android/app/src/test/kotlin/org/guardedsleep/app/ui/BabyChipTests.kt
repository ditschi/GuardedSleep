@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentChipUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * The baby kiosk's parent chip and 160 x 22 bar (`simplify-navigation` slice 5, `connection-status`
 * "Baby status line" and "Baby unit edge indicator"). Nodes are selected by id; the chip words come
 * from the string resources, which must exist first.
 */
class BabyChipTests : ShotBase() {
    private fun chipText(key: String): String {
        val app = RuntimeEnvironment.getApplication()
        val id = app.resources.getIdentifier(key, "string", app.packageName)
        assertNotEquals("the string $key exists", 0, id)
        return app.getString(id)
    }

    private val chips =
        mapOf(
            ParentChipUi.MONITORING to
                ("baby_chip_monitoring" to "native_ui_kiosk_chip_monitoring"),
            ParentChipUi.WAITING to ("baby_chip_waiting" to "native_ui_kiosk_chip_waiting"),
            ParentChipUi.NOT_MONITORING to
                ("baby_chip_not_monitoring" to "native_ui_kiosk_chip_not_monitoring"),
        )

    private fun state(chip: ParentChipUi, phase: LinkPhase = LinkPhase.CONNECTED) =
        BabyMonitorState(link = link(phase, 0, 0), parentChip = chip, kioskLocked = true)

    private fun ComposeUiTest.showKiosk(b: BabyMonitorState) = showKiosk(mutableStateOf(b))

    private fun ComposeUiTest.showKiosk(b: MutableState<BabyMonitorState>) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, forceDark = true) {
                BabyKioskScreen(
                    FakeAppController(app = BabyApp.copy(role = Role.BABY), baby = b.value)
                )
            }
        }
    }

    private fun ComposeUiTest.shownChips() = chips.filter { (_, v) ->
        onAllNodes(hasTestTag(v.first)).fetchSemanticsNodes().isNotEmpty()
    }

    // spec: connection-status/same-wording-dimmed

    // spec: device-setup/status-line-at-night

    // spec: connection-status/chip-above-the-status-line
    @Test
    fun theDimmedKioskShowsExactlyTheChipOfTheState() = runComposeUiTest {
        val shown = mutableStateOf(state(ParentChipUi.MONITORING))
        showKiosk(shown)
        for ((chip, ids) in chips) {
            shown.value = state(chip)
            waitForIdle()
            assertEquals(listOf(chip), shownChips().keys.toList())
            onNodeWithTag(ids.first).assertIsDisplayed()
        }
    }

    // spec: connection-status/chip-above-the-status-line
    @Test
    fun theChipSaysItsWordsAndSitsAboveTheStatusLine() = runComposeUiTest {
        showKiosk(state(ParentChipUi.MONITORING))
        val chip = onNodeWithTag("baby_chip_monitoring").fetchSemanticsNode()
        val status = onNodeWithTag("baby_status").fetchSemanticsNode()
        onNodeWithTag("baby_chip_monitoring").assertIsDisplayed()
        assertTrue(chip.boundsInRoot.bottom <= status.boundsInRoot.top)
        val text = chipText(chips.getValue(ParentChipUi.MONITORING).second)
        assertEquals("Parent is monitoring", text)
    }

    // spec: connection-status/parent-stopped-kiosk-at-touch-wake
    @Test
    fun theTouchWokenKioskShowsTheSameWords() = runComposeUiTest {
        showKiosk(state(ParentChipUi.NOT_MONITORING, LinkPhase.PEER_STOPPED))
        val dimmed = chipText(chips.getValue(ParentChipUi.NOT_MONITORING).second)
        onNodeWithTag("baby_kiosk").performTouchInput {
            down(center)
            up()
        }
        waitForIdle()
        onNodeWithTag("baby_chip_not_monitoring").assertIsDisplayed()
        assertEquals("Parent isn't monitoring", dimmed)
    }

    // spec: connection-status/bar-size
    @Test
    fun theVerifiedParentBarIs160By22() = runComposeUiTest {
        showKiosk(state(ParentChipUi.MONITORING))
        onNodeWithTag("baby_kiosk_mark_bar")
            .assertWidthIsEqualTo(160.dp)
            .assertHeightIsEqualTo(22.dp)
    }

    // spec: connection-status/parent-stopped-kiosk-dimmed
    @Test
    fun aDeliberateStopShowsTheOrangeSplitBarOfTheSameSize() = runComposeUiTest {
        showKiosk(state(ParentChipUi.NOT_MONITORING, LinkPhase.PEER_STOPPED))
        onNodeWithTag("baby_kiosk_mark_split")
            .assertWidthIsEqualTo(160.dp)
            .assertHeightIsEqualTo(22.dp)
    }

    // spec: connection-status/needs-attention-keeps-the-chip
    @Test
    fun aLowBatteryKeepsTheGreenChipAndAddsTheSquare() = runComposeUiTest {
        showKiosk(state(ParentChipUi.MONITORING).copy(ownBatteryPct = 10))
        onNodeWithTag("baby_chip_monitoring").assertIsDisplayed()
        onNodeWithTag("baby_kiosk_mark_bar").assertIsDisplayed()
        onNodeWithTag("baby_kiosk_attention").assertIsDisplayed()
    }

    // spec: connection-status/talk-running

    // spec: connection-status/talk-hides-chip-and-bar
    @Test
    fun aGrantedTalkHidesTheChipAndTheBar() = runComposeUiTest {
        showKiosk(state(ParentChipUi.MONITORING).copy(parentTalking = true))
        onNodeWithTag("baby_talking").assertIsDisplayed()
        assertTrue(shownChips().isEmpty())
        assertTrue(onAllNodes(hasTestTag("baby_kiosk_mark_bar")).fetchSemanticsNodes().isEmpty())
    }
}
