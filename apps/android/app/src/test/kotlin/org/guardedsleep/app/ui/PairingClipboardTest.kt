package org.guardedsleep.app.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.screens.CLIP_LABEL
import org.guardedsleep.app.ui.screens.clearPairingClip
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The pairing code holds the PSK, so it leaves the clipboard again (C6). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class PairingClipboardTest {
    private val cm =
        ApplicationProvider.getApplicationContext<Context>()
            .getSystemService(ClipboardManager::class.java)

    @Test
    fun ourClipIsCleared() {
        cm.setPrimaryClip(ClipData.newPlainText(CLIP_LABEL, "code"))
        clearPairingClip(cm)
        assertNull(
            cm.primaryClip?.takeIf {
                it.itemCount > 0 && it.getItemAt(0).text?.isNotEmpty() == true
            }
        )
    }

    @Test
    fun aClipTheUserCopiedSinceStaysAlone() {
        cm.setPrimaryClip(ClipData.newPlainText("note", "milk"))
        clearPairingClip(cm)
        assertEquals("milk", cm.primaryClip?.getItemAt(0)?.text.toString())
    }
}
