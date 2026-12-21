package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.common.StatusLine
import org.guardedsleep.app.ui.common.statusLineOf
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildQuestionUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.OtherChildStateUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * `parent-alerts` "Banner priority on the monitor": the status line shows the first that applies:
 * connection alarm, alert, child-state question, own child state, the other parent's state, Quiet,
 * gentle start, Listen.
 */
class StatusLinePriorityTest {
    private val now = 10_000_000L
    private val up = ParentMonitorState(link = LinkUi(phase = LinkPhase.CONNECTED))
    private val quiet = PauseUi(now + 120_000)
    private val own = ChildStateUi(ChildModeUi.VISIT, untilWallMs = now + 900_000)
    private val other = OtherChildStateUi(ChildModeUi.VISIT, "Anna", now, now + 900_000)

    private fun line(p: ParentMonitorState) =
        statusLineOf(p, AlertSettingUi.SOUND_AND_VIBRATION, now)

    // spec: parent-alerts/status-line-shows-the-first-that-applies
    @Test
    fun quietWinsOverListen() {
        assertEquals(
            StatusLine.Paused(now + 120_000),
            line(up.copy(pause = quiet, listen = ListenMode.ON)),
        )
    }

    // spec: parent-alerts/status-line-shows-the-first-that-applies
    @Test
    fun theOtherParentsStateWinsOverQuiet() {
        assertEquals(
            StatusLine.OtherChild(other),
            line(up.copy(pause = quiet, otherChildState = other)),
        )
    }

    // spec: parent-alerts/status-line-shows-the-first-that-applies
    @Test
    fun anOwnStateWinsOverTheOtherParentsAndAQuestionWinsOverBoth() {
        val both = up.copy(childState = own, otherChildState = other, pause = quiet)
        assertEquals(StatusLine.OwnChild(own), line(both))
        assertEquals(StatusLine.ChildQuestion, line(both.copy(childQuestion = ChildQuestionUi())))
    }

    // spec: parent-alerts/status-line-shows-the-first-that-applies
    @Test
    fun anAlertWinsOverTheChildStateLinesAndAConnectionAlarmWinsOverAnAlert() {
        val alert = up.copy(noiseAlertActive = true, childState = own)
        assertEquals(StatusLine.NoiseNow, line(alert))
        val lost = alert.copy(link = LinkUi(phase = LinkPhase.RECONNECTING, level = 2))
        assertEquals(null, line(lost))
    }
}
