package org.guardedsleep.app

import org.guardedsleep.app.media.AmbientCapture
import org.guardedsleep.app.media.AmbientCaptureFactory
import org.guardedsleep.app.media.AmbientMeasurer
import org.guardedsleep.app.media.AmbientResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The platform measurer (`adapt-alert-volume-to-surroundings`, "The measurer holds nothing"). */
class AmbientMeasurerTest {
    /** A capture that hands out loud frames and counts what the measurer did to it. */
    private class FakeCapture(private val sample: Short = 3_000) : AmbientCapture {
        var frames = 0
        var closed = false
        var started = false
        var startOk = true

        override fun start(): Boolean {
            started = true
            return startOk
        }

        override fun read(buf: ShortArray): Int {
            frames++
            buf.fill(sample)
            return buf.size
        }

        override fun close() {
            closed = true
        }
    }

    private class Fixture(
        var inFlight: Boolean = true,
        var speaker: Boolean = true,
        var inCall: Boolean = false,
        val capture: FakeCapture = FakeCapture(),
    ) {
        var opens = 0
        val factory =
            object : AmbientCaptureFactory {
                override fun inCall() = this@Fixture.inCall

                override fun open(): AmbientCapture {
                    opens++
                    return capture
                }
            }

        fun measurer() = AmbientMeasurer(factory, { speaker }, { inFlight })
    }

    @Test
    fun noCaptureOpensWithoutAnAlertInFlight() {
        // spec: parent-alerts/request-without-an-alert-failure
        val f = Fixture(inFlight = false)
        val r = f.measurer().measure(1_000)
        assertEquals(AmbientResult.Refused, r)
        assertEquals(0, f.opens)
    }

    @Test
    fun noCaptureOpensDuringACall() {
        // spec: parent-alerts/no-measurement-during-a-call
        val f = Fixture(inCall = true)
        assertEquals(AmbientResult.Unavailable, f.measurer().measure(1_000))
        assertEquals(0, f.opens)
        assertEquals(false, f.capture.started)
    }

    @Test
    fun aSecondRequestDuringAMeasurementIsDropped() {
        // spec: parent-alerts/second-request-while-one-is-open-failure
        lateinit var m: AmbientMeasurer
        var inner: AmbientResult? = null
        var opens = 0
        val base = FakeCapture()
        val factory = AmbientCaptureFactory {
            opens++
            object : AmbientCapture by base {
                override fun read(buf: ShortArray): Int {
                    if (inner == null) inner = m.measure(1_000)
                    return base.read(buf)
                }
            }
        }
        m = AmbientMeasurer(factory, { true }, { true })
        assertTrue(m.measure(1_000) is AmbientResult.Frames)
        assertEquals(AmbientResult.Dropped, inner)
        assertEquals(1, opens)
    }

    @Test
    fun theWindowIsFixedWhateverTheCoreAsksFor() {
        // spec: parent-alerts/window-is-fixed
        val f = Fixture()
        val r = f.measurer().measure(60_000)
        assertEquals(10, f.capture.frames)
        assertEquals(10, (r as AmbientResult.Frames).values.size)
        assertTrue(f.capture.closed)
    }

    @Test
    fun aBluetoothOrHeadphoneRouteOpensNoCapture() {
        // spec: parent-alerts/route-checked-first
        val f = Fixture(speaker = false)
        assertEquals(AmbientResult.Unavailable, f.measurer().measure(1_000))
        assertEquals(0, f.opens)
    }

    @Test
    fun aCaptureThatDoesNotStartIsUnavailableAndClosed() {
        val f = Fixture(capture = FakeCapture().also { it.startOk = false })
        assertEquals(AmbientResult.Unavailable, f.measurer().measure(1_000))
        assertTrue(f.capture.closed)
    }

    @Test
    fun theLevelOfAFrameIsItsRmsOfFullScale() {
        val f = Fixture(capture = FakeCapture(16_384))
        val r = f.measurer().measure(1_000) as AmbientResult.Frames
        assertEquals(0.5, r.values.first(), 1e-9)
    }

    @Test
    fun theCaptureIsClosedWhenAReadFails() {
        val cap =
            object : AmbientCapture {
                var closed = false

                override fun start() = true

                override fun read(buf: ShortArray): Int = throw IllegalStateException("boom")

                override fun close() {
                    closed = true
                }
            }
        val m = AmbientMeasurer({ cap }, { true }, { true })
        assertEquals(AmbientResult.Unavailable, m.measure(1_000))
        assertTrue(cap.closed)
    }

    private fun repoRoot(): java.io.File {
        var d: java.io.File? = java.io.File("").absoluteFile
        while (d != null && !java.io.File(d, "openspec/config.yaml").exists()) d = d.parentFile
        return checkNotNull(d) { "repo root not found" }
    }

    // spec: parent-alerts/measurer-holds-ten-values
    @Test
    fun theMeasurerSourceHoldsTenValuesAndNoManifestComponentReachesIt() {
        // The source rules live in the lint script (run by `just lint`); this runs it as a test.
        val root = repoRoot()
        val run =
            ProcessBuilder("bash", java.io.File(root, "scripts/lint-ambient-measurer.sh").path)
                .redirectErrorStream(true)
                .start()
        val output = run.inputStream.bufferedReader().readText()
        assertEquals(output, 0, run.waitFor())
        // Only the launcher activity is exported, besides the Quick Settings tile service that only
        // the system may bind; no component names the measurer.
        val manifests =
            listOf("app", "platform").map {
                java.io.File(root, "apps/android/$it/src/main/AndroidManifest.xml").readText()
            }
        val exported = manifests.sumOf { manifest ->
            Regex("""<(activity|service|receiver|provider)[^>]*>""")
                .findAll(manifest)
                .map { it.value }
                .filterNot { it.contains("BIND_QUICK_SETTINGS_TILE") }
                .count { it.contains("""android:exported="true"""") }
        }
        assertEquals(1, exported)
        assertTrue(manifests.none { it.contains("Ambient") })
    }
}
