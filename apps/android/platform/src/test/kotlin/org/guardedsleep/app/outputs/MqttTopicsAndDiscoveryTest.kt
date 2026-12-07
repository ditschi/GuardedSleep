package org.guardedsleep.app.outputs

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Topic prefix rules (design D4) and the Home Assistant discovery documents (JVM snapshot). */
class MqttTopicsAndDiscoveryTest {
    private val id = "abcd2345abcd2345abcd234567"

    private fun config(installId: String = id, prefix: String = "guardedsleep") =
        MqttConfig(
            MqttEndpoint("192.168.1.20", 1883, tls = false),
            user = "gs-user",
            password = "s3cret-pass",
            prefix = prefix,
            installId = installId,
        )

    @Test
    fun aPlainPrefixIsValid() {
        listOf("guardedsleep", "home/baby", "a", "x".repeat(64)).forEach {
            assertTrue("'$it' is valid", MqttTopics.isValidPrefix(it))
        }
    }

    @Test
    fun wildcardsNulDollarAndReservedPrefixesAreRefused() {
        listOf("a+b", "#", "a/#", "a\u0000b", "\$SYS", "\$x/y", "x".repeat(65), "homeassistant")
            .forEach {
                assertFalse(
                    "'${it.replace('\u0000', '0')}' is invalid",
                    MqttTopics.isValidPrefix(it),
                )
            }
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun theDiscoveryDocumentsMatchTheSnapshot() {
        val golden =
            checkNotNull(javaClass.getResource("/mqtt/discovery-default.json"))
                .readText()
                .replace("ID", id)
        val expected = JSONArray(golden)

        val actual = MqttDiscovery.messages(config())

        assertEquals(expected.length(), actual.size)
        for (i in 0 until expected.length()) {
            val want = expected.getJSONObject(i)
            assertEquals(want.getString("topic"), actual[i].topic)
            assertEquals(want.getBoolean("retained"), actual[i].retained)
            assertEquals(
                actual[i].topic,
                plain(want.getJSONObject("payload")),
                plain(JSONObject(actual[i].payload)),
            )
        }
    }

    /** Order-independent form of a JSON value: maps, lists and scalars. */
    private fun plain(v: Any?): Any? =
        when (v) {
            is JSONObject -> v.keys().asSequence().associateWith { plain(v.get(it)) }
            is JSONArray -> (0 until v.length()).map { plain(v.get(it)) }
            else -> v
        }

    @Test
    fun uniqueIdsComeFromTheInstallIdAndTwoInstallsShareNone() {
        val one = MqttDiscovery.messages(config("aaaa2222aaaa2222aaaa222222"))
        val two = MqttDiscovery.messages(config("bbbb3333bbbb3333bbbb333333"))

        val idsOne = one.map { JSONObject(it.payload).getString("unique_id") }
        val idsTwo = two.map { JSONObject(it.payload).getString("unique_id") }
        assertEquals(3, idsOne.size)
        assertTrue(idsOne.all { "aaaa2222aaaa2222aaaa222222" in it })
        assertTrue((idsOne intersect idsTwo.toSet()).isEmpty())
    }

    @Test
    fun noDiscoveryDocumentCarriesCredentialsAHostOrADeviceName() {
        val all = MqttDiscovery.messages(config()).joinToString("\n") { it.topic + it.payload }

        assertTrue("there are documents to check", all.isNotEmpty())
        listOf("s3cret-pass", "gs-user", "192.168.1.20").forEach { assertFalse(it, it in all) }
    }

    @Test
    fun theDiscoveryTopicsFollowThePrefix() {
        val docs = MqttDiscovery.messages(config(prefix = "home/baby"))

        assertTrue(docs.isNotEmpty())
        docs.forEach {
            val p = JSONObject(it.payload)
            assertTrue(p.getString("state_topic").startsWith("home/baby/$id/"))
            assertEquals("home/baby/$id/availability", p.getString("availability_topic"))
        }
    }
}
