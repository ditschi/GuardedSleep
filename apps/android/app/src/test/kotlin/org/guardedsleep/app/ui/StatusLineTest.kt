package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.common.StatusLine
import org.guardedsleep.app.ui.common.statusLineOf
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * The status line: one answer to "what does this phone do now", one case per state. The web client
 * mirrors the table in `status-line.ts` with the same cases.
 */
class StatusLineTest {
    private val now = 10_000_000L
    private val default = AlertSettingUi.SOUND_AND_VIBRATION

    private fun up(p: ParentMonitorState = ParentMonitorState()) =
        p.copy(link = LinkUi(phase = LinkPhase.CONNECTED))

    private fun line(p: ParentMonitorState, setting: AlertSettingUi = default) =
        statusLineOf(p, setting, now)

    @Test
    fun watchingWithTheDefaultSettingAlertsAtOnce() {
        assertEquals(StatusLine.AtOnce, line(up()))
    }

    @Test
    fun theSessionSettingWinsOverTheStoredDefault() {
        val screenOnly = AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(false, 0))
        assertEquals(StatusLine.ScreenOnly, line(up(ParentMonitorState(alertSetting = screenOnly))))
    }

    @Test
    fun aDelayedChannelNamesTheSetting() {
        val vibrateFirst = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(true, 60_000))
        assertEquals(StatusLine.Custom(vibrateFirst), line(up(), vibrateFirst))
    }

    @Test
    fun aPauseNamesItsEndTime() {
        val p = up(ParentMonitorState(pause = org.guardedsleep.app.ui.model.PauseUi(now + 600_000)))
        assertEquals(StatusLine.Paused(now + 600_000, 2), line(p))
    }

    @Test
    fun anEndedPauseIsWatchingAgain() {
        val p = up(ParentMonitorState(pause = org.guardedsleep.app.ui.model.PauseUi(now - 1)))
        assertEquals(StatusLine.AtOnce, line(p))
    }

    @Test
    fun listenSaysWhatTheRoomSoundDoes() {
        assertEquals(StatusLine.Listening, line(up(ParentMonitorState(listen = ListenMode.ON))))
    }

    @Test
    fun theGentleWindowStaysWatching() {
        // The gentle banner owns that window; the line keeps the watching case.
        val p = up(ParentMonitorState(softWindowUntilWallMs = now + 300_000))
        assertEquals(StatusLine.AtOnce, line(p))
    }

    @Test
    fun aRunningNoiseAlertSaysSo() {
        assertEquals(StatusLine.NoiseNow, line(up(ParentMonitorState(noiseAlertActive = true))))
    }

    @Test
    fun withoutALinkThereIsNothingToPromise() {
        assertNull(line(ParentMonitorState()))
    }

    @Test
    fun aPauseStillShowsWhileTheLinkIsDown() {
        val p = ParentMonitorState(pause = org.guardedsleep.app.ui.model.PauseUi(now + 60_000))
        assertEquals(StatusLine.Paused(now + 60_000, 2), line(p))
    }
}
