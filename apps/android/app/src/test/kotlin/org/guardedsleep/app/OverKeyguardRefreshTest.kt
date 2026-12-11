package org.guardedsleep.app

import android.content.Intent
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The D2 refresh points of the cached over-keyguard state; it fails closed. */
class OverKeyguardRefreshTest {
    @Test
    fun screenOffAndUserPresentMoveTheState() {
        // spec: lock-screen-status/names-return-after-an-unlock
        val state = OverKeyguardRefresh()
        assertTrue("starts closed", state.value)
        state.onAction(Intent.ACTION_USER_PRESENT)
        assertFalse("an unlock opens the names", state.value)
        state.onAction(Intent.ACTION_SCREEN_OFF)
        assertTrue("screen off closes them at once", state.value)
        state.onAction(Intent.ACTION_USER_PRESENT)
        assertFalse(state.value)
    }
}
