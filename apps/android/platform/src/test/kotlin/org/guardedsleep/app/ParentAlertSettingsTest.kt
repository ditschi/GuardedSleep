package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.AlertOutput
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parent's alert gain and output as the platform applies and stores them (`parent-alerts`). */
class ParentAlertSettingsTest : LinkHarness() {
    private fun parentGains() = net.gainCalls.filter { !it.first }.map { it.second }

    @Test
    fun theStoredGainReachesTheEngineAtTheRunStartAsStored() {
        // spec: parent-alerts/gain-zero
        // Only the percent is observable here: the factor (pct / 100, 0.0 for 0 %) is computed
        // inside LibWebRtcMediaEngine, which needs the native libwebrtc. A factor assertion needs
        // a pure mapping function outside `media/libwebrtc` (see the slice 5 report).
        val (_, parent) = pair()
        parent.controller.updateSettings { it.copy(alertGainPct = 0) }
        await("the zero gain reached the engine") { parentGains().lastOrNull() == 0 }
    }

    @Test
    fun outOfRangePercentsAreHandedToTheEngineUnclamped() {
        // spec: parent-alerts/gain-outside-the-range
        // The limit to 0..200 % (factors 2.0 and 0.0) lives in LibWebRtcMediaEngine, which has no
        // JVM seam; this pins that nothing before it alters the value.
        val (_, parent) = pair()
        for (pct in listOf(250, -10, 100)) {
            parent.controller.updateSettings { it.copy(alertGainPct = pct) }
            await("gain $pct reached the engine") { parentGains().lastOrNull() == pct }
        }
    }

    @Test
    fun aGainChangeAppliesToTheRunningEngineWithoutARestart() {
        // spec: parent-alerts/gain-changed-during-an-event
        val (_, parent) = pair()
        val enginesBefore = net.medias.size
        val attemptsBefore = net.attemptsCreated.get()
        val noiseBefore = parent.sink.noise.size
        parent.controller.updateSettings { it.copy(alertGainPct = 50) }
        await("50 % reached the engine") { parentGains().lastOrNull() == 50 }
        scheduler.runUntilIdle()
        assertEquals(enginesBefore, net.medias.size)
        assertEquals(attemptsBefore, net.attemptsCreated.get())
        assertEquals(noiseBefore, parent.sink.noise.size)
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
