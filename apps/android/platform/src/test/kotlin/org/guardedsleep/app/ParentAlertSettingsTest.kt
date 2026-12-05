package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.media.playbackGainFactor
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.AlertOutput
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parent's alert gain and output as the platform applies and stores them (`parent-alerts`). */
class ParentAlertSettingsTest : LinkHarness() {
    private fun parentGains() = net.gainCalls.filter { !it.first }.map { it.second }

    @Test
    fun gainZeroPlaysAtFactorZeroAndTheStoredPercentReachesTheEngine() {
        // spec: parent-alerts/gain-zero
        assertEquals(0.0, playbackGainFactor(0), 0.0)
        val (_, parent) = pair()
        parent.controller.updateSettings { it.copy(alertGainPct = 0) }
        await("the zero gain reached the engine") { parentGains().lastOrNull() == 0 }
    }

    @Test
    fun outOfRangePercentsAreLimitedToTheRange() {
        // spec: parent-alerts/gain-outside-the-range
        assertEquals(2.0, playbackGainFactor(250), 0.0)
        assertEquals(0.0, playbackGainFactor(-10), 0.0)
        assertEquals(0.0, playbackGainFactor(-5), 0.0)
        assertEquals(1.0, playbackGainFactor(100), 0.0)
        // Nothing before the engine alters the stored value.
        val (_, parent) = pair()
        for (pct in listOf(250, -10, 100)) {
            parent.controller.updateSettings { it.copy(alertGainPct = pct) }
            await("gain $pct reached the engine") { parentGains().lastOrNull() == pct }
        }
    }

    @Test
    fun aGainChangeAppliesToTheRunningEngineWithoutRestartingTheEvent() {
        // spec: parent-alerts/gain-changed-during-an-event
        val (_, parent) = pair()
        net.medias.forEach { if (it.baby) it.micRms = 0.3 else it.remoteRms = 0.3 }
        await("a noise event started") { parent.sink.fullNoiseAlerts == 1 }
        val enginesBefore = net.medias.size
        val attemptsBefore = net.attemptsCreated.get()
        parent.controller.updateSettings { it.copy(alertGainPct = 50) }
        await("50 % reached the engine") { parentGains().lastOrNull() == 50 }
        assertEquals(0.5, playbackGainFactor(50), 0.0)
        scheduler.advanceBy(5_000)
        assertEquals(1, parent.sink.fullNoiseAlerts)
        assertEquals(enginesBefore, net.medias.size)
        assertEquals(attemptsBefore, net.attemptsCreated.get())
    }

    @Test
    fun gainAndOutputStayOnTheDeviceAndAreNotSentToThePeer() {
        // spec: parent-alerts/output-stays-on-the-device
        val (_, parent) = pair()
        val sent = CopyOnWriteArrayList<String>()
        net.onSend = { sent += it }
        parent.controller.updateSettings {
            it.copy(alertOutput = AlertOutput.SPEAKER_ONLY, alertGainPct = 50)
        }
        await("the output reached the engine") {
            net.speakerOnlyCalls.any { !it.first && it.second }
        }
        scheduler.advanceBy(30_000)
        assertEquals(AlertOutput.SPEAKER_ONLY, parent.settings.current.settings.alertOutput)
        assertEquals(50, parent.settings.current.settings.alertGainPct)
        val names = StoredPairing::class.java.declaredFields.map { it.name.lowercase() }
        assertTrue(
            "the pairing record carries $names",
            names.none { "gain" in it || "output" in it },
        )
        val leaked = sent.filter {
            Regex("gain|output|speaker", RegexOption.IGNORE_CASE).containsMatchIn(it)
        }
        assertEquals(emptyList<String>(), leaked)
    }
}
