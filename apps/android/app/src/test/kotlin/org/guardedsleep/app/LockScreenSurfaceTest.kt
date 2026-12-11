package org.guardedsleep.app

import android.app.Activity
import android.app.KeyguardManager
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.os.Looper
import android.view.WindowManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.ui.FakeAppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/** Slice 1 of `monitor-over-lock-screen`: the monitor over the lock screen while a session runs. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LockScreenSurfaceTest {
    private class FakeLockSurface : LockSurface {
        val calls = mutableListOf<Boolean>()

        override fun show(over: Boolean) {
            calls += over
        }
    }

    private val context: Context = ApplicationProvider.getApplicationContext()
    private val surface = FakeLockSurface()
    private val dismissRequests = mutableListOf<Activity>()
    private val controller =
        FakeAppController(
            app =
                AppState(
                    role = Role.PARENT,
                    onboardingDone = true,
                    paired = true,
                    monitoring = true,
                )
        )

    @Before
    fun install() {
        MainActivity.controllerProvider = { controller }
        MainActivity.lockSurfaceProvider = { surface }
        LockScreenEntryActivity.controllerProvider = { controller }
        // Robolectric's ShadowKeyguardManager records no dismiss request, so the entry activity
        // takes the request through this seam (design "Testing seams").
        LockScreenEntryActivity.requestDismiss = { activity, _ -> dismissRequests += activity }
    }

    @After
    fun restore() {
        MainActivity.controllerProvider = { it.graph().controller }
        MainActivity.lockSurfaceProvider = { null }
        LockScreenEntryActivity.controllerProvider = { it.graph().controller }
        LockScreenEntryActivity.requestDismiss = { _, _ -> }
    }

    private fun main(extras: Intent.() -> Unit = {}): MainActivity =
        Robolectric.buildActivity(
                MainActivity::class.java,
                Intent(context, MainActivity::class.java).apply(extras),
            )
            .setup()
            .get()

    private fun entry(): LockScreenEntryActivity =
        Robolectric.buildActivity(
                LockScreenEntryActivity::class.java,
                Intent(context, LockScreenEntryActivity::class.java)
                    .putExtra("destination", "settings")
                    .putExtra(AlertIntents.EXTRA_KIND, AlertIntents.KIND_NOISE),
            )
            .setup()
            .get()

    private fun keyguard() = shadowOf(context.getSystemService(KeyguardManager::class.java))

    private fun info(cls: Class<*>) =
        context.packageManager.getActivityInfo(ComponentName(context, cls), 0)

    private fun flag(info: ActivityInfo, name: String) =
        info.flags and ActivityInfo::class.java.getField(name).getInt(null) != 0

    private fun Activity.keepsScreenOn() =
        window.attributes.flags and WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON != 0

    @Test
    fun wakeShowsTheMonitorWithoutUnlock() {
        // spec: lock-screen-status/wake-shows-the-monitor-without-unlock
        keyguard().setKeyguardLocked(true)
        main()
        assertEquals("asked to show over the lock screen", true, surface.calls.lastOrNull())
    }

    @Test
    fun theMonitorNeverWakesOrHoldsTheScreen() {
        // spec: lock-screen-status/screen-timeout-applies
        val activity = main()
        assertFalse("never keeps the screen on", activity.keepsScreenOn())
        assertFalse(
            "never turns the screen on",
            activity.window.attributes.flags and WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON !=
                0,
        )
        assertFalse(flag(info(MainActivity::class.java), "FLAG_TURN_SCREEN_ON"))
        assertFalse(
            "show-when-locked only at runtime, while a session runs",
            flag(info(MainActivity::class.java), "FLAG_SHOW_WHEN_LOCKED"),
        )
    }

    @Test
    fun theOngoingNotificationOpensTheEntryActivity() {
        // spec: lock-screen-status/another-app-was-in-front-at-lock-time
        val entry = info(LockScreenEntryActivity::class.java)
        assertTrue("entry is show-when-locked", flag(entry, "FLAG_SHOW_WHEN_LOCKED"))
        assertFalse("entry is not exported", entry.exported)
        val notification =
            StatusNotifier(context, context.graph().entryPoints) { null }
                .build(Role.PARENT, LinkUi())
        val pending = shadowOf(notification.contentIntent)
        assertTrue("immutable", pending.flags and PendingIntent.FLAG_IMMUTABLE != 0)
        assertEquals(
            LockScreenEntryActivity::class.java.name,
            pending.savedIntent.component?.className,
        )
    }

    @Test
    fun entryWithASessionStartsTheMonitorAndFinishes() {
        // spec: lock-screen-status/another-app-was-in-front-at-lock-time
        keyguard().setKeyguardLocked(true)
        val entry = entry()
        val started = shadowOf(entry).nextStartedActivity
        assertEquals(MainActivity::class.java.name, started?.component?.className)
        assertTrue("extras never travel on", started?.extras == null || started.extras!!.isEmpty)
        assertTrue("entry finishes", entry.isFinishing)
        assertTrue("no dismiss with a session", dismissRequests.isEmpty())
    }

    @Test
    fun entryWithoutASessionAsksForAnUnlockFirst() {
        // spec: lock-screen-status/session-stopped
        controller.appFlow.value = controller.appFlow.value.copy(monitoring = false)
        keyguard().setKeyguardLocked(true)
        val entry = entry()
        assertEquals("a dismiss was requested", 1, dismissRequests.size)
        assertNull("MainActivity waits for the unlock", shadowOf(entry).nextStartedActivity)
    }

    @Test
    fun stoppingTheSessionTakesTheMonitorOffTheLockScreen() {
        // spec: lock-screen-status/session-stopped
        main()
        assertEquals(true, surface.calls.lastOrNull())
        controller.appFlow.value = controller.appFlow.value.copy(monitoring = false)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(false, surface.calls.last())
    }

    @Test
    fun theBabyKioskShowsOverTheLockScreenAndLeavesItAfterStop() {
        // spec: device-setup/kiosk-over-the-system-lock-screen
        // spec: device-setup/stopped-baby-shows-the-system-lock-screen
        controller.appFlow.value = controller.appFlow.value.copy(role = Role.BABY)
        keyguard().setKeyguardLocked(true)
        main()
        assertEquals("the kiosk asks show(true)", true, surface.calls.lastOrNull())
        controller.appFlow.value = controller.appFlow.value.copy(monitoring = false)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("after Stop it asks show(false)", false, surface.calls.last())
    }

    @Test
    fun extrasOnTheMonitorNeverChangeTheDestination() {
        // spec: lock-screen-status/another-app-was-in-front-at-lock-time
        main { putExtra("destination", "settings") }
        assertTrue("no controller call from extras", controller.calls.isEmpty())
    }

    @Test
    fun theAlertStillCoversTheMonitor() {
        // spec: lock-screen-status/alert-covers-the-monitor
        // Guard: AlertActivity keeps its own show-when-locked and turn-screen-on manifest flags.
        val alert = info(AlertActivity::class.java)
        assertTrue(flag(alert, "FLAG_SHOW_WHEN_LOCKED"))
        assertTrue(flag(alert, "FLAG_TURN_SCREEN_ON"))
    }
}
