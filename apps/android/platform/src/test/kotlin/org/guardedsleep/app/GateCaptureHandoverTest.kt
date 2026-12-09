package org.guardedsleep.app

import org.guardedsleep.app.media.GateCaptureHandover
import org.guardedsleep.app.media.GateRecorder
import org.junit.Assert.assertEquals
import org.junit.Test

class GateCaptureHandoverTest {
    private class FakeRecorder(var failure: String? = null) : GateRecorder {
        var starts = 0
        var stops = 0
        var running = false

        override fun start(): String? {
            starts++
            if (failure == null) running = true
            return failure
        }

        override fun stop() {
            stops++
            running = false
        }
    }

    private val reports = mutableListOf<String>()

    private fun handover(r: FakeRecorder) = GateCaptureHandover(r) { reports += it }

    @Test
    fun startsTheOwnRecorderInitially() {
        val r = FakeRecorder()
        handover(r).begin()
        assertEquals(true, r.running)
        assertEquals(1, r.starts)
    }

    @Test
    fun theModuleStartStopsTheOwnRecorder() {
        val r = FakeRecorder()
        val h = handover(r).apply { begin() }
        h.onAdmStart()
        assertEquals(false, r.running)
        assertEquals(1, r.stops)
    }

    @Test
    fun theModuleStopRestartsIt() {
        val r = FakeRecorder()
        val h = handover(r).apply { begin() }
        h.onAdmStart()
        h.onAdmStop()
        assertEquals(true, r.running)
        assertEquals(2, r.starts)
    }

    @Test
    fun duplicateCallbacksAreIdempotent() {
        val r = FakeRecorder()
        val h = handover(r).apply { begin() }
        h.begin()
        assertEquals(1, r.starts)
        h.onAdmStart()
        h.onAdmStart()
        assertEquals(1, r.stops)
        h.onAdmStop()
        h.onAdmStop()
        assertEquals(2, r.starts)
        assertEquals(true, r.running)
    }

    @Test
    fun releaseStopsItAndBlocksLaterStarts() {
        val r = FakeRecorder()
        val h = handover(r).apply { begin() }
        h.release()
        assertEquals(false, r.running)
        h.onAdmStart()
        h.onAdmStop()
        h.begin()
        assertEquals(1, r.starts)
        assertEquals(false, r.running)
    }

    @Test
    fun aStartFailureIsReportedAndNotRetriedInALoop() {
        val r = FakeRecorder(failure = "init")
        val h = handover(r).apply { begin() }
        assertEquals(listOf("init"), reports)
        h.onAdmStop()
        h.onAdmStop()
        assertEquals(1, r.starts) // a stop without a preceding module start does not retry
        assertEquals(0, r.stops)
    }

    @Test
    fun aThrowingRecorderIsReportedNotRaised() {
        val h =
            GateCaptureHandover(
                object : GateRecorder {
                    override fun start(): String? = error("boom")

                    override fun stop() = Unit
                }
            ) {
                reports += it
            }
        h.begin()
        assertEquals(listOf("exception"), reports)
    }
}
