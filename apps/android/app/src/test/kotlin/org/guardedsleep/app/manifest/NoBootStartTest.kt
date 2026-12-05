package org.guardedsleep.app.manifest

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** In alpha nothing starts monitoring after a reboot (`parent-alerts`, design D3). */
class NoBootStartTest {
    // The merged manifest of the debug unit-test variant: the app, the platform library and every
    // dependency merged. Read as text because Robolectric's package parser fails on this JRE
    // (FileDescriptor internals); unit tests run with the module directory as working directory.
    private val merged =
        File("build/intermediates/merged_manifest/debugUnitTest/mergeDebugUnitTestManifest")
            .resolve("AndroidManifest.xml")

    @Test
    fun theMergedManifestHasNoBootReceiverAndNoBootPermission() {
        // spec: parent-alerts/no-start-after-a-reboot
        assertTrue("merged manifest not found at ${merged.path}", merged.isFile)
        val xml = merged.readText()
        assertTrue("the manifest looks empty", "<application" in xml && "MonitorService" in xml)
        val offenders =
            listOf("RECEIVE_BOOT_COMPLETED", "BOOT_COMPLETED", "LOCKED_BOOT_COMPLETED").filter {
                it in xml
            }
        assertEquals(emptyList<String>(), offenders)
        assertEquals(
            emptyList<String>(),
            Regex("""<receiver[^>]*android:name="([^"]*)"""")
                .findAll(xml)
                .map { it.groupValues[1] }
                .filter { it.contains("boot", ignoreCase = true) }
                .toList(),
        )
    }
}
