package org.guardedsleep.app.manifest

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.guardedsleep.app.outputs.OutputSettingsStore
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

/**
 * The sealed output settings never leave the device through backup or device transfer
 * (`alert-outputs` "Output secrets"). The sealed file sits in the app's `file` domain, so every
 * backup section must exclude that domain (or the file itself) and include nothing.
 */
class BackupRulesTest {
    private val xml = File("src/main/res/xml") // unit tests run in the module directory

    private fun sections(file: String): Map<String, List<Element>> {
        val root =
            DocumentBuilderFactory.newInstance()
                .newDocumentBuilder()
                .parse(xml.resolve(file))
                .documentElement
        return if (root.tagName == "full-backup-content") mapOf("full-backup" to children(root))
        else
            (0 until root.childNodes.length)
                .mapNotNull { root.childNodes.item(it) as? Element }
                .associate { it.tagName to children(it) }
    }

    private fun children(e: Element) =
        (0 until e.childNodes.length).mapNotNull { e.childNodes.item(it) as? Element }

    private fun coversSealedFile(rule: Element) =
        rule.tagName == "exclude" &&
            rule.getAttribute("domain") == "file" &&
            rule.getAttribute("path").let {
                it.isEmpty() || it == OutputSettingsStore.FILE_NAME
            }

    @Test
    fun bothRuleFilesExcludeTheSealedOutputSettingsInEverySection() {
        // spec: alert-outputs/backup-rules-exclude-the-output-settings
        val expected =
            mapOf(
                "backup_rules.xml" to setOf("full-backup"),
                "data_extraction_rules.xml" to setOf("cloud-backup", "device-transfer"),
            )
        for ((file, names) in expected) {
            val found = sections(file)
            assertEquals("$file sections", names, found.keys)
            for ((section, rules) in found) {
                assertTrue(
                    "$file/$section does not exclude ${OutputSettingsStore.FILE_NAME}",
                    rules.any(::coversSealedFile),
                )
                assertTrue(
                    "$file/$section includes something",
                    rules.none { it.tagName == "include" },
                )
            }
        }
    }
}
