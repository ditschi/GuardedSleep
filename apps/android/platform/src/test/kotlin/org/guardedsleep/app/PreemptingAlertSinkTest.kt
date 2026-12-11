package org.guardedsleep.app

import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.fixtures.FakeMedia
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.FakeTransport
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.fixtures.PairingSlotsAt
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.fixtures.rolePairings
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.LinkListener
import org.guardedsleep.app.link.LinkRunner
import org.guardedsleep.app.link.PreemptingAlertSink
import org.guardedsleep.app.link.Run
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role as UiRole
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.defaultLinkConfig

/** A parent alert that sounds ends a running talk first, so no tone plays into an open talk. */
class PreemptingAlertSinkTest {
    @get:Rule val tmp = TemporaryFolder()
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)
    private val inputs = mutableListOf<LinkInput>()

    private fun sinkWithRunningTalk(): PreemptingAlertSink {
        val pairings = rolePairings(PairingSlotsAt(tmp.newFolder(), UiRole.PARENT))
        val run = Run(1, UiRole.PARENT, ConnectionId("1"), null, true, pairings)
        run.runner =
            LinkRunner(
                config =
                    defaultLinkConfig(
                        Role.PARENT,
                        PairingPayload.b64(ByteArray(32) { 1 }),
                        ByteArray(32),
                    ),
                signaling = SignalingFactory { _, l -> FakeTransport(net, l) },
                mediaFactory = { FakeMedia(net, baby = false) },
                clock = scheduler,
                executor = scheduler.executor(),
                listener = SilentListener,
                entropy = 0L,
                inputTap = { inputs += it },
            )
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

    private object SilentListener : LinkListener {
        override fun onStatus(status: LinkStatus, at: ElapsedMs) = Unit

        override fun onEvent(event: LinkEvent, at: ElapsedMs) = Unit

        override fun onTick(at: ElapsedMs) = Unit

        override fun onMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onRemoteLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onTalkMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) = Unit

        override fun onTornDown() = Unit
    }
}
