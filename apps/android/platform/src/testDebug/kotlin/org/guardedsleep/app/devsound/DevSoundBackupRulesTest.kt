package org.guardedsleep.app.devsound

import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test

/** The store lives in `filesDir` and the export in the external files folder. */
class DevSoundBackupRulesTest {
    private fun excludes(file: String): Set<String> =
        Regex("""<exclude domain="([a-z_]+)"""")
            .findAll(File("../app/src/main/res/xml/$file").readText())
            .map { it.groupValues[1] }
            .toSet()

    // spec: sound-classification/nothing-is-sent-over-the-network
    @Test
    fun cloudBackupAndTransferExcludeTheStoreAndTheExport() {
        for (file in listOf("backup_rules.xml", "data_extraction_rules.xml")) {
            val domains = excludes(file)
            assertTrue("$file excludes file", "file" in domains)
            assertTrue("$file excludes external", "external" in domains)
        }
    }
}
