package org.guardedsleep.app

import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.media.Kbps
import org.guardedsleep.app.media.SendCounters
import org.guardedsleep.app.media.SendGate
import org.guardedsleep.app.media.SendPort
import org.guardedsleep.app.media.SendReport
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Mute that stops the RTP stream, with the quiet-send and resume self-checks (`quiet-link-no-rtp`
 * 2.2).
 */
class SendGateTest {
    private val scheduler = ManualScheduler()
    private val calls = mutableListOf<String>()
    private val leaks = mutableListOf<Int>()
    private var resumeFailures = 0

    /** Packets per second the sender emits while [sending] says so; 100 bytes each. */
    private var pps = { _: Boolean -> 0L }
    private var attached = false
    private var enabled = true
    private var packets = 0L
    private var lastAt = scheduler.elapsedMs()

    private fun roll() {
        val now = scheduler.elapsedMs()
        packets += pps(attached) * (now - lastAt) / 1000
        lastAt = now
    }

    private val port =
        object : SendPort {
            override fun setTrack(attached: Boolean): Boolean {
                roll()
                this@SendGateTest.attached = attached
                calls += "track:$attached"
                return true
            }

            override fun setTrackEnabled(enabled: Boolean) {
                this@SendGateTest.enabled = enabled
                calls += "enabled:$enabled"
            }

            override fun counters(callback: (SendCounters?) -> Unit) {
                roll()
                callback(SendCounters(packets, packets * 100))
            }
        }

    private val report =
        object : SendReport {
            override fun quietSendLeak(rate: Kbps) {
                leaks += rate.value
            }

            override fun audioResumeFailed() {
                resumeFailures++
            }
        }

    private val gate = SendGate(port, scheduler.executor(), report)

    // spec: audio-monitoring/quiet-night
    @Test
    fun muteDisablesTheTrackThenDetachesItInOneOrderedStep() {
        attached = true
        gate.setSending(false)
        scheduler.runUntilIdle()
        assertEquals(listOf("enabled:false", "track:false"), calls)
    }

    @Test
    fun resumeAttachesTheTrackThenEnablesIt() {
        gate.setSending(false)
        scheduler.runUntilIdle()
        calls.clear()
        pps = { a -> if (a) 50 else 0 }
        gate.setSending(true)
        scheduler.advanceBy(100)
        assertEquals(listOf("track:true", "enabled:true"), calls)
    }

    // spec: audio-monitoring/quiet-night
    @Test
    fun aSilentSenderRaisesNoLeak() {
        pps = { _ -> 0 }
        gate.setSending(false)
        scheduler.advanceBy(15_000)
        assertTrue(leaks.isEmpty())
    }

    // spec: audio-monitoring/browser-that-keeps-sending
    @Test
    fun packetsGrowingTenSecondsAfterTheMuteReportTheLeakRate() {
        pps = { _ -> 50 } // 100 B * 50 /s = 40 kbit/s
        gate.setSending(false)
        scheduler.advanceBy(15_000)
        assertEquals(listOf(40), leaks)
    }

    @Test
    fun aResumeBeforeTheCheckCancelsIt() {
        pps = { _ -> 50 }
        gate.setSending(false)
        scheduler.advanceBy(5_000)
        gate.setSending(true)
        scheduler.advanceBy(15_000)
        assertTrue(leaks.isEmpty())
    }

    // spec: audio-monitoring/audio-does-not-resume
    @Test
    fun noPacketGrowthWithinASecondOfTheResumeReportsTheFailure() {
        pps = { _ -> 0 }
        gate.setSending(false)
        scheduler.advanceBy(100)
        gate.setSending(true)
        scheduler.advanceBy(1_500)
        assertEquals(1, resumeFailures)
    }

    // spec: audio-monitoring/audio-does-not-resume
    @Test
    fun aRetryThatStillSendsNothingReportsAgain() {
        pps = { _ -> 0 }
        gate.setSending(true)
        scheduler.advanceBy(1_500)
        gate.setSending(false)
        scheduler.advanceBy(100)
        gate.setSending(true)
        scheduler.advanceBy(1_500)
        assertEquals(2, resumeFailures)
    }

    @Test
    fun aResumeThatSendsPacketsReportsNothing() {
        pps = { a -> if (a) 50 else 0 }
        gate.setSending(false)
        scheduler.advanceBy(100)
        gate.setSending(true)
        scheduler.advanceBy(3_000)
        assertEquals(0, resumeFailures)
        assertTrue(leaks.isEmpty())
    }

    @Test
    fun aGateThatDoesNotOwnTheTrackLeavesItEnabled() {
        val shared = SendGate(port, scheduler.executor(), report, ownsTrack = false)
        shared.setSending(false)
        scheduler.runUntilIdle()
        assertEquals(listOf("track:false"), calls)
    }

    // spec: audio-monitoring/quiet-night
    @Test
    fun aMuteTakenBeforeNegotiationHoldsOnceTheSenderExists() {
        // Before the local description the sender has no encoding: a detach is silently lost.
        var negotiated = false
        var live = true
        val early =
            object : SendPort {
                override fun setTrack(attached: Boolean): Boolean {
                    if (negotiated || attached) live = attached
                    return true
                }

                override fun setTrackEnabled(enabled: Boolean) = Unit

                override fun counters(callback: (SendCounters?) -> Unit) = callback(null)
            }
        val g = SendGate(early, scheduler.executor(), report)
        g.setSending(false)
        scheduler.runUntilIdle()
        negotiated = true
        g.senderNegotiated()
        scheduler.runUntilIdle()
        assertEquals(false, live)
    }

    @Test
    fun aResumeBeforeNegotiationIsNotUndoneByTheNegotiation() {
        val seen = mutableListOf<Boolean>()
        val p =
            object : SendPort {
                override fun setTrack(attached: Boolean): Boolean = true.also { seen += attached }

                override fun setTrackEnabled(enabled: Boolean) = Unit

                override fun counters(callback: (SendCounters?) -> Unit) = callback(null)
            }
        val g = SendGate(p, scheduler.executor(), report)
        g.setSending(false)
        g.setSending(true)
        scheduler.runUntilIdle()
        seen.clear()
        g.senderNegotiated()
        scheduler.runUntilIdle()
        assertTrue(seen.isEmpty())
    }
}
