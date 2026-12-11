@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.app.Activity
import android.os.Vibrator
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.KioskMinBrightness
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.LocalUnlockGate
import org.guardedsleep.app.ui.common.UnlockGate
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/**
 * The baby kiosk over the system lock screen (`device-setup` "Baby kiosk over the system lock
 * screen", `lock-screen-status` "Every other action asks for an unlock" and "No names over the lock
 * screen"). The baby has two parents connected, one named "Mom's Pixel", and the connection is
 * named "Nursery". A fake [UnlockGate] stands for the keyguard, as in [OverKeyguardGateTest].
 */
class OverKeyguardKioskTest : ShotBase() {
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

    private val names = listOf("Nursery", "Mom's Pixel")

    private val app =
        AppState(
            role = Role.BABY,
            onboardingDone = true,
            paired = true,
            monitoring = true,
            connections =
                listOf(
                    ConnectionUi(ConnectionId("1"), "Nursery", isDefault = true, selected = true)
                ),
        )

    private fun baby(parents: ParentDevicesUi? = ParentDevicesUi(2, 2)) =
        BabyMonitorState(
            link = Connected,
            kioskLocked = true,
            parentName = "Mom's Pixel",
            parentDevices = parents,
            ownBatteryPct = 64,
            ownPlugged = true,
            chargerSeen = true,
            firstContactElapsedMs = ELAPSED - 10_000,
        )

    private fun controller(parents: ParentDevicesUi? = ParentDevicesUi(2, 2)) =
        FakeAppController(app = app, baby = baby(parents))

    private fun ComposeUiTest.show(
        c: FakeAppController,
        gate: FakeGate = FakeGate(),
        overKeyguard: Boolean = true,
    ): () -> Activity {
        var activity: Activity? = null
        setContent {
            activity = LocalContext.current.findActivity()
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides overKeyguard,
                LocalUnlockGate provides gate,
            ) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) { BabyKioskScreen(c) }
            }
        }
        waitForIdle()
        return { checkNotNull(activity) }
    }

    private fun ComposeUiTest.touch() {
        onNodeWithTag("baby_kiosk").performTouchInput {
            down(center)
            up()
        }
        waitForIdle()
    }

    /** The a11y action opens the Stop confirmation, as hold-and-slide does for a screen reader. */
    private fun ComposeUiTest.openStopDialog() {
        val actions =
            onNodeWithTag("baby_kiosk").fetchSemanticsNode().config[SemanticsActions.CustomActions]
        runOnUiThread { actions.first().action() }
        waitForIdle()
    }

    private fun ComposeUiTest.holdAndSlide() {
        onNodeWithTag("baby_kiosk").performTouchInput { down(Offset(center.x, height - 100f)) }
        mainClock.advanceTimeBy(700)
        onNodeWithTag("baby_kiosk").performTouchInput { moveBy(Offset(0f, -600f)) }
        onNodeWithTag("baby_kiosk").performTouchInput { up() }
        waitForIdle()
    }

    /** Every text and content description of every root (the dialog is a root of its own). */
    private fun ComposeUiTest.allTexts(): List<String> {
        val out = mutableListOf<String>()
        fun walk(n: SemanticsNode) {
            n.config.getOrNull(SemanticsProperties.Text)?.forEach { out += it.text }
            n.config.getOrNull(SemanticsProperties.EditableText)?.let { out += it.text }
            n.config.getOrNull(SemanticsProperties.ContentDescription)?.let { out += it }
            n.children.forEach(::walk)
        }
        onAllNodes(isRoot(), useUnmergedTree = true).fetchSemanticsNodes().forEach(::walk)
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

    // spec: device-setup/kiosk-over-the-system-lock-screen
    @Test
    fun twoConnectedParentsReadAsTheirCountNotAName() = runComposeUiTest {
        show(controller())
        touch()
        onNodeWithTag("baby_peer")
            .assertTextContains(
                RuntimeEnvironment.getApplication()
                    .resources
                    .getQuantityString(R.plurals.native_ui_kiosk_parents_connected, 2, 2),
                substring = true,
            )
        onNodeWithTag("baby_kiosk_battery").assertTextContains("64", substring = true)
    }

    // spec: device-setup/kiosk-over-the-system-lock-screen
    @Test
    fun oneOrNoConnectedParentReadsAsItsCount() {
        for ((parents, expected) in
            listOf(
                ParentDevicesUi(1, 2) to "1 parent connected",
                ParentDevicesUi(0, 2) to "No parent connected",
            )) {
            runComposeUiTest {
                show(controller(parents))
                touch()
                onNodeWithTag("baby_peer").assertTextContains(expected, substring = true)
            }
        }
    }

    // spec: lock-screen-status/named-pairings-stay-hidden-while-locked-failure
    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheTouchedKioskHoldsAName() = runComposeUiTest {
        show(controller())
        assertNoNames("the kiosk")
        touch()
        onNodeWithTag("baby_row_connection")
            .assertTextContains(
                RuntimeEnvironment.getApplication()
                    .getString(R.string.native_ui_common_baby_unit_default),
                substring = true,
            )
        assertNoNames("the touched kiosk")
    }

    // spec: lock-screen-status/named-pairings-stay-hidden-while-locked-failure
    // spec: pairing/names-stay-off-the-monitor-over-the-lock-screen-failure-guard
    @Test
    fun noTextOfTheKioskWithTheStopDialogOpenHoldsAName() = runComposeUiTest {
        show(controller())
        touch()
        openStopDialog()
        onNodeWithTag("dialog_unlock").assertExists()
        assertNoNames("the kiosk with the Stop dialog")
    }

    // spec: lock-screen-status/names-return-after-an-unlock
    @Test
    fun theNamesShowWhenNotOverTheKeyguard() = runComposeUiTest {
        show(controller(), overKeyguard = false)
        touch()
        onNodeWithTag("baby_peer").assertTextContains("Mom's Pixel", substring = true)
        onNodeWithTag("baby_row_connection").assertTextContains("Nursery", substring = true)
    }

    // spec: device-setup/kiosk-over-the-lock-screen-stays-silent-and-dim
    @Test
    fun theKioskNeverVibratesAndStaysAtTheMinimumBrightness() = runComposeUiTest {
        val vibrator =
            shadowOf(RuntimeEnvironment.getApplication().getSystemService(Vibrator::class.java))
        val quiet = FakeAppController(app = app, baby = baby().copy(firstContactElapsedMs = null))
        val activity = show(quiet, FakeGate())
        // The minimum holds until the first touch; a touch-wake raises it, which is the kiosk's own
        // rule, so only the untouched frame is asserted.
        assertEquals(KioskMinBrightness, activity().window.attributes.screenBrightness, 0.0001f)
        holdAndSlide()
        assertFalse("no vibration", vibrator.isVibrating)
    }

    // spec: lock-screen-status/stop-on-the-locked-baby-phone-failure
    @Test
    fun holdAndSlideAsksForAnUnlockAndTheBabyKeepsListeningWithoutIt() = runComposeUiTest {
        val gate = FakeGate()
        val c = controller()
        show(c, gate)
        holdAndSlide()
        assertEquals("hold-and-slide asks to unlock", 1, gate.requests)
        assertFalse("nothing before the unlock: ${c.calls}", "setKioskLocked:false" in c.calls)
        gate.cancel()
        waitForIdle()
        assertTrue("the baby keeps listening", c.appFlow.value.monitoring)
        assertFalse("still locked: ${c.calls}", "setKioskLocked:false" in c.calls)
    }

    // spec: lock-screen-status/stop-on-the-locked-baby-phone-failure
    @Test
    fun theStopConfirmationAsksForAnUnlockAndActsOnlyAfterIt() = runComposeUiTest {
        val gate = FakeGate()
        val c = controller()
        show(c, gate)
        touch()
        openStopDialog()
        onNodeWithTag("dialog_unlock_confirm").performClick()
        waitForIdle()
        assertEquals("Stop asks to unlock", 1, gate.requests)
        assertFalse("nothing before the unlock: ${c.calls}", "setKioskLocked:false" in c.calls)
        gate.unlock()
        waitForIdle()
        assertTrue("acts after the unlock: ${c.calls}", "setKioskLocked:false" in c.calls)
    }

    // spec: lock-screen-status/stop-on-the-locked-baby-phone-failure
    @Test
    fun everyClickableNodeOfTheKioskAsksForAnUnlock() {
        // Default deny, no allowlist on the baby; Cancel only closes the dialog (a dismiss).
        val dismissOnly = setOf("dialog_unlock_cancel")
        var count = 0
        runComposeUiTest {
            show(controller())
            touch()
            openStopDialog()
            count = onAllNodes(hasClickAction()).fetchSemanticsNodes().size
        }
        assertTrue("no clickable node found", count > 0)
        for (i in 0 until count) {
            runComposeUiTest {
                val gate = FakeGate()
                val c = controller()
                show(c, gate)
                touch()
                openStopDialog()
                val node = onAllNodes(hasClickAction())[i]
                val tag = node.fetchSemanticsNode().config.getOrNull(SemanticsProperties.TestTag)
                if (tag in dismissOnly) return@runComposeUiTest
                node.performClick()
                waitForIdle()
                assertEquals("clicking #$i ($tag) asks to unlock", 1, gate.requests)
                assertTrue("#$i ($tag) acted before the unlock: ${c.calls}", c.calls.isEmpty())
            }
        }
    }
}
