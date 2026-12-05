package org.guardedsleep.app.devsound

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class DevSoundExportTest {
    @get:Rule val tmp = TemporaryFolder()

    private fun rigWithOnePeriod(): DevSoundRig {
        val r = DevSoundRig(tmp.root)
        r.classify()
        r.keepAudio()
        r.feed(10.0, loud = false)
        r.feed(15.0, loud = true)
        r.feed(6.0, loud = false)
        return r
    }

    // spec: sound-classification/export-for-adb-pull
    @Test
    fun exportWritesDecryptedSnippetsAndOneReport() {
        val r = rigWithOnePeriod()
        r.dev.settings.export()
        r.settle()
        val files = r.exportDir.listFiles().orEmpty().map { it.name }.sorted()
        val wavs = files.filter { it.endsWith(".wav") }
        assertEquals(1, wavs.size)
        assertTrue("report.jsonl" in files)
        assertTrue(files.toString(), files.all { it.endsWith(".wav") || it in ALLOWED })
        val wav = File(r.exportDir, wavs.single()).readBytes()
        assertEquals("RIFF", String(wav, 0, 4))
        val report = File(r.exportDir, "report.jsonl").readLines().filter { it.isNotBlank() }
        assertEquals(1, report.size)
        val entry = org.json.JSONObject(report.single())
        assertEquals(wavs.single(), entry.getString("snippetFile"))
        assertTrue(r.dev.settings.state.value.exported)
    }

    // spec: sound-classification/export-folder-expires-after-24-h
    @Test
    fun theExportFolderIsDeletedAfter24HoursAndTheStoreStays() {
        val r = rigWithOnePeriod()
        r.dev.settings.export()
        r.settle()
        r.clock.advance(24 * 3_600_000L - 1)
        r.dev.sweep()
        assertTrue(r.exportDir.exists())
        r.clock.advance(1)
        r.dev.sweep()
        assertFalse(r.exportDir.exists())
        assertEquals(StoreCounts(1, 1), r.counts())
        assertFalse(r.dev.settings.state.value.exported)
    }

    // spec: sound-classification/export-folder-expires-after-24-h
    @Test
    fun anExportFolderLeftBehindWithoutAStampIsDeletedAtStart() {
        val r = DevSoundRig(tmp.root)
        r.exportDir.mkdirs()
        File(r.exportDir, "old.wav").writeBytes(ByteArray(10))
        r.dev.sweep()
        assertFalse(r.exportDir.exists())
    }

    // spec: sound-classification/export-for-adb-pull
    @Test
    fun exportLeavesNoTemporaryFiles() {
        val r = rigWithOnePeriod()
        r.dev.settings.export()
        r.settle()
        val all = tmp.root.walkTopDown().filter { it.isFile }.map { it.name }.toList()
        assertTrue(all.toString(), all.none { it.endsWith(".tmp") || it.endsWith(".part") })
    }

    // spec: sound-classification/nothing-is-sent-over-the-network
    @Test
    fun theSoundPackageImportsNoNetworkApi() {
        val banned =
            listOf(
                "java.net",
                "okhttp",
                "HttpURLConnection",
                "javax.net",
                "android.net.http",
                "DatagramSocket",
                "java.nio.channels.SocketChannel",
                "WebSocket",
            )
        val roots =
            listOf("src/debug/kotlin/org/guardedsleep/app/devsound")
                .map { File(it) }
                .filter {
                    it.exists()
                }
        assertTrue("sound package source not found", roots.isNotEmpty())
        val offenders =
            roots
                .flatMap { it.walkTopDown().filter { f -> f.extension == "kt" }.toList() }
                .flatMap { f ->
                    f.readLines()
                        .filter { it.trim().startsWith("import ") }
                        .flatMap { line ->
                            banned.filter { line.contains(it) }.map { "${f.name}: $line" }
                        }
                }
        assertEquals(emptyList<String>(), offenders)
    }

    private companion object {
        val ALLOWED = setOf("report.jsonl", "README.txt")
    }
}
