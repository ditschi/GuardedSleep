package org.guardedsleep.app

import android.app.KeyguardManager
import android.content.Context
import android.content.Intent
import android.os.Looper
import android.view.WindowManager
import androidx.compose.runtime.snapshots.Snapshot
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.FakeAppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * Screen capture while the monitor shows over the lock screen (`lock-screen-status`, design D3):
 * `FLAG_SECURE` while the state is true, and no recents screenshot while a session runs.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class OverKeyguardWindowTest {
    private class FakeLockSurface : LockSurface {
        val recents = mutableListOf<Boolean>()

        override fun show(over: Boolean) {}

        override fun recentsScreenshots(enabled: Boolean) {
            recents += enabled
        }
    }

    private val context: Context = ApplicationProvider.getApplicationContext()
    private val surface = FakeLockSurface()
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
    }

    @After
    fun restore() {
        MainActivity.controllerProvider = { it.graph().controller }
        MainActivity.lockSurfaceProvider = { null }
    }

    private val builder =
        Robolectric.buildActivity(
            MainActivity::class.java,
            Intent(context, MainActivity::class.java),
        )

    private fun main(): MainActivity = builder.setup().get()

    private fun MainActivity.secure() =
        window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0

    // spec: lock-screen-status/names-return-after-an-unlock
    @Test
    fun theWindowIsSecureOverTheKeyguardAndOpenAfterTheUnlock() {
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setKeyguardLocked(true)
        val activity = main()
        shadowOf(Looper.getMainLooper()).idle()
        assertTrue("FLAG_SECURE while over the keyguard", activity.secure())
        shadowOf(context.getSystemService(KeyguardManager::class.java)).setKeyguardLocked(false)
        // The receiver path is unit-tested in OverKeyguardRefreshTest; a resume re-reads the
        // keyguard
        // deterministically, whatever the broadcast order of a long suite.
        builder.pause().resume()
        // snapshotFlow reads the state only after the global snapshot is applied; Compose's frame
        // clock does that in production, nothing does in this test.
        Snapshot.sendApplyNotifications()
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("no FLAG_SECURE after the unlock", false, activity.secure())
    }

    // spec: parent-invite/no-copy-no-share
    @Test
    fun theWindowIsSecureWhileAnInviteCodeShows() {
        val activity = main()
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("open without an invite", false, activity.secure())
        controller.parentFlow.value =
            controller.parentFlow.value.copy(invite = InviteUi.Showing("invite-text", 0L))
        Snapshot.sendApplyNotifications()
        shadowOf(Looper.getMainLooper()).idle()
        assertTrue("FLAG_SECURE while the code shows", activity.secure())
        controller.parentFlow.value = controller.parentFlow.value.copy(invite = null)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("open after the invite ended", false, activity.secure())
    }

    // spec: lock-screen-status/stop-on-the-locked-parent-phone-failure
    @Test
    fun recentsKeepNoScreenshotWhileASessionRuns() {
        main()
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals("recents screenshots off", false, surface.recents.lastOrNull())
    }
}
