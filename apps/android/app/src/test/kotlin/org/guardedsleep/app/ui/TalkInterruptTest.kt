package org.guardedsleep.app.ui

import android.content.Context
import android.content.Intent
import android.os.Looper
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.common.TalkInterruptEffect
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/** Guard for the built behaviour that the locked-talk change restates in `talk-back`. */
@OptIn(ExperimentalTestApi::class)
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class TalkInterruptTest {
    // spec: talk-back/incoming-call-mid-hold
    @Test
    fun anInterruptionEndsTheTalkInProgress() = runComposeUiTest {
        var interrupts = 0
        setContent { TalkInterruptEffect { interrupts++ } }
        waitForIdle()
        val ctx = ApplicationProvider.getApplicationContext<Context>()
        ctx.sendBroadcast(Intent(Intent.ACTION_SCREEN_OFF))
        shadowOf(Looper.getMainLooper()).idle()
        waitForIdle()
        assertEquals("a screen-off interrupts the talk once", 1, interrupts)
    }
}
