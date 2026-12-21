package org.guardedsleep.app.ui

import android.app.Activity
import android.view.WindowManager
import org.guardedsleep.app.ui.common.SecureWindow
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
@org.robolectric.annotation.Config(sdk = [35])
class SecureWindowTest {
    private val window = Robolectric.buildActivity(Activity::class.java).setup().get().window

    private fun secure() = window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0

    // spec: sound-classification/review-screen-blocks-screenshots
    @Test
    fun theFlagStaysWhileTheReviewIsOpenAndTheCodeReasonEnds() {
        SecureWindow.hold(window, "dev-review")
        SecureWindow.hold(window, "main-secrets")
        SecureWindow.release(window, "main-secrets")
        assertTrue(secure())
        SecureWindow.release(window, "dev-review")
        assertFalse(secure())
    }

    @Test
    fun theFlagStaysWhileTheCodeShowsAndTheReviewCloses() {
        SecureWindow.hold(window, "main-secrets")
        SecureWindow.hold(window, "dev-review")
        SecureWindow.release(window, "dev-review")
        assertTrue(secure())
        SecureWindow.set(window, "main-secrets", false)
        assertFalse(secure())
    }
}
