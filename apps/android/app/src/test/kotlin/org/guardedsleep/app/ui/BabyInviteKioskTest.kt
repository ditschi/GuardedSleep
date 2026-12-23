@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.app.Activity
import android.view.View
import android.view.WindowManager
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.KioskWakeBrightness
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ManageParentsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The kiosk while the baby unit's own invite is in front (`baby-unit-invite`, slice 4): no
 * auto-lock, about 10 % brightness, restored on every end, and silent.
 */
class BabyInviteKioskTest : ShotBase() {
    private val showing = InviteUi.Showing("secret-text", 0L)

    private class Rig(
        val controller: FakeAppController,
        val activity: () -> Activity,
        val view: () -> View,
    ) {
        var elapsed = ELAPSED

        fun brightness() = activity().window.attributes.screenBrightness
    }

    private fun ComposeUiTest.show(invite: InviteUi?): Rig {
        var activity: Activity? = null
        var view: View? = null
        val app =
            AppState(
                role = Role.BABY,
                onboardingDone = true,
                paired = true,
                monitoring = true,
                babyConnections = listOf(ConnectionUi(ConnectionId("1"), "Parent 1", false, true)),
            )
        val controller = FakeAppController(app = app, baby = BabyMonitorState(invite = invite))
        lateinit var rig: Rig
        rig = Rig(controller, { checkNotNull(activity) }, { checkNotNull(view) })
        setContent {
            activity = LocalContext.current.findActivity()
            view = LocalView.current
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv.copy(ticking = true, elapsedNow = { rig.elapsed })
            ) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    ManageParentsScreen(controller, onBack = {})
                }
            }
        }
        return rig
    }

    private fun ComposeUiTest.idle(rig: Rig, ms: Long) {
        rig.elapsed += ms
        mainClock.advanceTimeBy(2_000)
        waitForIdle()
    }

    private fun Rig.locked() = "setKioskLocked:true" in controller.calls

    // spec: device-setup/code-on-screen-for-a-minute
    @Test
    fun theKioskDoesNotLockWhileTheCodeIsInFrontAndItIsDim() = runComposeUiTest {
        val rig = show(showing)
        idle(rig, 60_000)
        assertFalse("the kiosk locked with the code in front", rig.locked())
        onNodeWithTag("baby_invite_code").assertExists()
        assertEquals(KioskWakeBrightness, rig.brightness(), 0.0001f)
    }

    // spec: device-setup/code-on-screen-for-a-minute
    @Test
    fun theQuestionAboutADeviceKeepsTheKioskOpenToo() = runComposeUiTest {
        val rig = show(InviteUi.Joined("Grandma's tablet", "4821"))
        idle(rig, 60_000)
        assertFalse(rig.locked())
    }

    @Test
    fun withoutAnInviteTheListLocksAfter30Seconds() = runComposeUiTest {
        val rig = show(null)
        idle(rig, 31_000)
        assertTrue(rig.locked())
    }

    // spec: device-setup/brightness-restored-after-the-invite
    // spec: pairing/pairing-in-a-dark-room
    @Test
    fun brighterRaisesTheScreenAndEveryEndRestoresItAndTheLockTimer() = runComposeUiTest {
        val rig = show(showing)
        onNodeWithTag("baby_invite_brighter").performClick()
        waitForIdle()
        assertTrue("brighter raises it", rig.brightness() > KioskWakeBrightness)

        // The invite ends (Add, Not this device, Cancel, a timeout or a lock all clear it).
        rig.controller.babyFlow.value = BabyMonitorState(invite = null)
        waitForIdle()
        assertEquals(
            "back to the system value",
            WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE,
            rig.brightness(),
            0.0001f,
        )
        // The 30 s lock runs again from the end of the invite, not from the last touch.
        idle(rig, 20_000)
        assertFalse("locked 20 s after the end", rig.locked())
        idle(rig, 11_000)
        assertTrue("locks 30 s after the end", rig.locked())
    }

    // spec: device-setup/silent-invite-failure-guard
    @Test
    fun theInviteMakesNoSoundAndNoVibration() = runComposeUiTest {
        val rig = show(InviteUi.Joined("Grandma's tablet", "4821"))
        waitForIdle()
        val view = rig.view()
        assertFalse(view.isHapticFeedbackEnabled)
        assertFalse(view.isSoundEffectsEnabled)
        onNodeWithTag("baby_invite_add").performClick()
        assertEquals(
            listOf("babyInviteInFront true", "answerBabyInvite true"),
            rig.controller.calls.filter { "Invite" in it },
        )
        rig.controller.babyFlow.value = BabyMonitorState(invite = null)
        waitForIdle()
        assertTrue("the view is as it was after the invite", view.isSoundEffectsEnabled)
    }
}
