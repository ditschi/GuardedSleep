package org.guardedsleep.app

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `baby-hub-five-parents` design section 4, security round 3 I2: the "places full" tag binds to the
 * attempt's DTLS fingerprints, so the platform must create a fresh certificate per attempt.
 * libwebrtc does that unless the adapter hands it a certificate, so no source of the adapter
 * package may set or cache one. A guard of built behaviour (it passes today): it fails the day an
 * adapter reuses a certificate across attempts.
 */
class DtlsCertificatePerAttemptTest {
    private val reuse = Regex("""RtcCertificatePem|\.certificate\s*=|generateCertificate""")

    // spec: link-supervision/replayed-places-full-attack
    @Test
    fun noAdapterSourceSetsOrCachesADtlsCertificate() {
        // Unit tests run with the module directory (apps/android/platform) as working directory.
        val dir = File("src/main/kotlin/org/guardedsleep/app/media/libwebrtc")
        val sources = dir.walkTopDown().filter { it.isFile && it.extension == "kt" }.toList()
        assertTrue("no adapter sources found; wrong working directory?", sources.isNotEmpty())
        val offenders = sources.filter { reuse.containsMatchIn(it.readText()) }.map { it.name }
        assertEquals(emptyList<String>(), offenders)
    }
}
