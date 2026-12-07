package org.guardedsleep.app.manifest

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The test CA of the wss test servers is trusted by debug builds only, and only when `GS_TEST_CA`
 * was set (build.gradle.kts, `GenerateDebugNetworkConfig`). Release resources carry no trust anchor
 * and no `debug-overrides`. Unit tests run with the module directory as working directory.
 */
class TestCaTrustTest {
    private val main = File("src/main")
    private val release = File("src/release")
    private val debug = File("src/debug")

    private fun xmlFiles(dir: File): List<File> =
        dir.walkTopDown().filter { it.isFile && it.extension == "xml" }.toList()

    @Test
    fun releaseResourcesHaveNoDebugOverridesAndNoCertificates() {
        val config = File(main, "res/xml/network_security_config.xml")
        assertTrue("missing ${config.path}", config.isFile)
        val offenders =
            (xmlFiles(File(main, "res")) + xmlFiles(release)).filter {
                val text = it.readText()
                "debug-overrides" in text || "<certificates" in text || "trust-anchors" in text
            }
        assertEquals(emptyList<File>(), offenders)
        val rawFiles =
            (File(main, "res").walkTopDown() + release.walkTopDown()).filter {
                it.isFile && it.path.contains("/raw/")
            }
        assertEquals(emptyList<File>(), rawFiles.toList())
    }

    @Test
    fun theMainManifestKeepsTheBaseConfigAndOnlyDebugSwapsIt() {
        assertTrue("@xml/network_security_config" in File(main, "AndroidManifest.xml").readText())
        assertTrue("@xml/gs_nsc_debug" in File(debug, "AndroidManifest.xml").readText())
        val releaseManifest = File(release, "AndroidManifest.xml")
        assertFalse(releaseManifest.exists() && "gs_nsc_debug" in releaseManifest.readText())
    }

    @Test
    fun noCheckedInDebugResourceCarriesACertificate() {
        // The CA is generated per machine under target/dev-tls; nothing of it is committed.
        val checkedIn = debug.walkTopDown().filter { it.isFile }.toList()
        assertEquals(
            emptyList<File>(),
            checkedIn.filter { it.extension in setOf("crt", "pem", "key", "cer", "der") },
        )
        assertEquals(emptyList<File>(), xmlFiles(debug).filter { "<certificates" in it.readText() })
        assertFalse(File(debug, "res/raw").exists())
    }
}
