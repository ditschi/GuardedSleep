package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.GateRequestState

class SensitivityViewTest {
    // spec: audio-monitoring/legacy-unpinned-parent
    @Test
    fun connectedWithoutTheCoresWordTheControlIsNotOffered() {
        val view = SensitivityView()

        assertEquals(SensitivityButtonUi.HIDDEN, view.ui(true, null).button)
    }

    // spec: audio-monitoring/legacy-unpinned-parent
    @Test
    fun resetThenReconnectUnpinnedShowsTheDisabledButton() {
        val view = SensitivityView()
        view.onGateControl(true)
        view.reset()
        assertEquals(SensitivityButtonUi.HIDDEN, view.ui(true, null).button)

        view.onGateControl(false)

        assertEquals(SensitivityButtonUi.DISABLED_NEEDS_RECONNECT, view.ui(true, null).button)
        assertEquals(SensitivityButtonUi.HIDDEN, view.ui(false, null).button)
    }

    @Test
    fun theCoresYesOffersTheControlOnlyWhileConnected() {
        val view = SensitivityView()
        view.onGateControl(true)

        assertEquals(SensitivityButtonUi.ENABLED, view.ui(true, null).button)
        assertEquals(SensitivityButtonUi.HIDDEN, view.ui(false, null).button)
    }

    @Test
    fun aLostLinkShowsNoTooSoonOrUndoAndAResetForgetsTheRequest() {
        val view = SensitivityView()
        view.onGateControl(true)
        view.onRequest(GateRequestState.PENDING)
        view.onTooSoon()
        view.onUndo(true)

        val lost = view.ui(false, null)
        assertFalse(lost.tooSoon)
        assertFalse(lost.undoAvailable)

        view.reset()
        view.onGateControl(true)
        val back = view.ui(true, null)
        assertNull(back.request)
        assertFalse(back.tooSoon)
        assertFalse(back.undoAvailable)
    }
}
