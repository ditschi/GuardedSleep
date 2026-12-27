package org.guardedsleep.app

import org.guardedsleep.app.link.IceStatsSampler
import org.guardedsleep.app.link.RtpLossSampler
import org.guardedsleep.app.media.IceCounters
import org.guardedsleep.app.media.IceStatsParser
import org.guardedsleep.app.media.RawStat
import org.guardedsleep.app.net.NetworkTypes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.CandidateType
import uniffi.guardedsleep_core.NetworkType

/** The 5 s ICE and RTP statistics feed of the link rating (`quiet-link-no-rtp` 2.4). */
class IceStatsTest {
    private fun raw(id: String, type: String, vararg m: Pair<String, Any>) =
        RawStat(id, type, m.toMap())

    private val selected =
        listOf(
            raw("T1", "transport", "selectedCandidatePairId" to "P1"),
            raw("P2", "candidate-pair", "currentRoundTripTime" to 9.0),
            raw(
                "P1",
                "candidate-pair",
                "currentRoundTripTime" to 0.042,
                "requestsSent" to 10L,
                "responsesReceived" to 9L,
                "localCandidateId" to "L1",
            ),
            raw("L1", "local-candidate", "candidateType" to "relay", "ip" to "10.0.0.1"),
        )

    @Test
    fun theSelectedPairGivesRttCountersAndTheLocalCandidateType() {
        assertEquals(
            IceCounters("P1", 42, 10, 9, CandidateType.RELAY),
            IceStatsParser.parse(selected),
        )
    }

    @Test
    fun peerReflexiveCountsAsServerReflexive() {
        val stats = selected.map {
            if (it.id == "L1") raw("L1", "local-candidate", "candidateType" to "prflx") else it
        }
        assertEquals(CandidateType.SRFLX, IceStatsParser.parse(stats)?.localCandidate)
    }

    // spec: link-supervision/browser-without-ice-statistics
    @Test
    fun withoutASelectedPairThereAreNoIceStatistics() {
        assertNull(IceStatsParser.parse(listOf(raw("T1", "transport"))))
        assertNull(IceStatsParser.parse(emptyList()))
    }

    private fun counters(sent: Long, received: Long, pair: String = "P1", rttMs: Long? = null) =
        IceCounters(pair, rttMs, sent, received, CandidateType.HOST)

    @Test
    fun theConsentCounterOfChromeIsPreferredOverTheRequestCounter() {
        val stats = selected.map {
            if (it.id != "P1") it else it.copy(members = it.members + ("consentRequestsSent" to 5L))
        }
        assertEquals(5L, IceStatsParser.parse(stats)?.requestsSent)
    }

    @Test
    fun theSamplerTurnsCumulativeCountersIntoDeltasPerInterval() {
        val sampler = IceStatsSampler { NetworkType.CELLULAR }
        sampler.sample(counters(10, 10), attempt = 1u)
        val second = sampler.sample(counters(20, 19, rttMs = 45), attempt = 1u)
        assertEquals(10u, second?.consentSent)
        assertEquals(9u, second?.consentReceived)
        assertEquals(45UL, second?.rttMs)
        assertEquals(NetworkType.CELLULAR, second?.network)
        assertEquals(CandidateType.HOST, second?.localCandidateType)
    }

    @Test
    fun theFirstReadingOfAPairIsABaselineAndCountsNothing() {
        val sampler = IceStatsSampler { null }
        val first = sampler.sample(counters(10, 4, rttMs = 40), attempt = 1u)
        assertEquals(0u to 0u, first?.consentSent to first?.consentReceived)
        assertEquals(40UL, first?.rttMs)
        sampler.sample(counters(12, 6), attempt = 1u)
        val switched = sampler.sample(counters(50, 30, pair = "P2"), attempt = 1u)
        assertEquals(0u to 0u, switched?.consentSent to switched?.consentReceived)
        val after = sampler.sample(counters(52, 31, pair = "P2"), attempt = 1u)
        assertEquals(2u to 1u, after?.consentSent to after?.consentReceived)
        val nextAttempt = sampler.sample(counters(60, 40, pair = "P2"), attempt = 2u)
        assertEquals(0u to 0u, nextAttempt?.consentSent to nextAttempt?.consentReceived)
    }

    @Test
    fun aCounterThatGoesBackwardsIsClampedToZero() {
        val sampler = IceStatsSampler { null }
        sampler.sample(counters(20, 20), attempt = 1u)
        val s = sampler.sample(counters(5, 3), attempt = 1u)
        assertEquals(0u, s?.consentSent)
        assertEquals(0u, s?.consentReceived)
    }

    @Test
    fun noCountersMeansNoSampleAndNeverAnAddress() {
        assertNull(IceStatsSampler { null }.sample(null, attempt = 1u))
    }

    @Test
    fun rtpLossIsTheLostShareOfTheIntervalAndNeedsTwentyPackets() {
        val s = RtpLossSampler()
        assertNull(s.sample(received = 10, lost = 0))
        val f = s.sample(received = 110, lost = 25) // delta 100 received, 25 lost
        assertEquals(0.2, f!!, 1e-9)
        assertNull(s.sample(received = 115, lost = 25))
    }

    @Test
    fun theNetworkTypeFollowsTheTransports() {
        assertEquals(NetworkType.WIFI, NetworkTypes.of(wifi = true, cellular = false))
        assertEquals(NetworkType.CELLULAR, NetworkTypes.of(wifi = false, cellular = true))
        assertEquals(NetworkType.OTHER, NetworkTypes.of(wifi = false, cellular = false))
        assertNull(NetworkTypes.of(wifi = null, cellular = null))
    }
}
