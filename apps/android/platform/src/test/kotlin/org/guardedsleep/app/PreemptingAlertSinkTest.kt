package org.guardedsleep.app

import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.fixtures.PairingSlotsAt
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.fixtures.rolePairings
import org.guardedsleep.app.link.PreemptingAlertSink
import org.guardedsleep.app.link.Run
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role as UiRole
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import uniffi.guardedsleep_core.LinkInput

/** A parent alert that sounds ends a running talk first, so no tone plays into an open talk. */
class PreemptingAlertSinkTest {
    @get:Rule val tmp = TemporaryFolder()
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)
    private val inputs = mutableListOf<LinkInput>()

    private fun sinkWithRunningTalk(): PreemptingAlertSink {
        val pairings = rolePairings(PairingSlotsAt(tmp.newFolder(), UiRole.PARENT))
        val run = Run(1, UiRole.PARENT, ConnectionId("1"), null, true, pairings)
        run.runner = parentRunner(scheduler, net) { inputs += it }
        return PreemptingAlertSink(RecordingSink(), currentRun = { run }, talkActive = { true })
    }

    private fun preempts(sink: PreemptingAlertSink, notice: Notice): Boolean {
        inputs.clear()
        sink.notice(notice)
        scheduler.runUntilIdle()
        return inputs.any { it is LinkInput.AlertPreemptsTalk }
    }

    // spec: talk-back/battery-warning-during-a-talk
    @Test
    fun aCriticalBatteryWarningWithSoundEndsTheTalkFirst() {
        assertEquals(true, preempts(sinkWithRunningTalk(), Notice.LowBattery(5, critical = true)))
    }

    @Test
    fun aSilentBatteryNoticeLeavesTheTalkRunning() {
        assertEquals(
            false,
            preempts(sinkWithRunningTalk(), Notice.LowBattery(15, critical = false)),
        )
    }
}
