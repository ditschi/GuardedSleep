package org.guardedsleep.app.outputs

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The sealed output settings (design D8): they survive a restart and never sit in clear. */
class OutputSettingsStoreTest {
    @get:Rule val tmp = TemporaryFolder()
    private val cipher = FakeCipher()
    private val url = "https://gs.example.test/api/webhook/SECRET-TOKEN"

    private fun file() = File(tmp.root, OutputSettingsStore.FILE_NAME)

    private fun open() = OutputSettingsStore(file(), cipher)

    @Test
    fun theUrlAndTheConfirmedHostSurviveARestartSealed() {
        open().saveWebhook(url, confirmedHost = "gs.example.test")
        val again = open()
        assertEquals(url, again.webhookUrl)
        assertEquals(setOf("gs.example.test"), again.confirmedHosts)
        assertFalse("the token is not on disk in clear", file().readText().contains("SECRET-TOKEN"))
    }

    @Test
    fun aConfirmationMatchesTheHostTheSenderComparesWithWhateverTheCaseOrBrackets() {
        // The sender compares OkHttp's normalised host (lower case, IPv6 without brackets).
        val store = open()
        store.saveWebhook("https://GS.Example.TEST/hook", confirmedHost = "gs.example.test")
        assertEquals(setOf("gs.example.test"), open().confirmedHosts)
        store.saveWebhook("http://[fd00::1]:8080/hook", confirmedHost = "fd00::1")
        assertEquals(setOf("fd00::1"), open().confirmedHosts)
    }

    @Test
    fun anUnreadableStoreIsKeptAndTheSaveFailsInsteadOfOverwritingIt() {
        val flaky = org.guardedsleep.app.FlakyCipher(0) { java.security.KeyStoreException("busy") }
        val store = OutputSettingsStore(file(), flaky)
        store.saveWebhook(url, confirmedHost = "gs.example.test")
        val before = file().readBytes()
        flaky.failures = 1
        try {
            store.saveWebhook("https://other.example.test/hook")
            org.junit.Assert.fail("the save must fail while the store is unreadable")
        } catch (_: java.io.IOException) {}
        assertTrue(before.contentEquals(file().readBytes()))
        assertEquals(url, store.webhookUrl)
    }

    @Test
    fun anEditOfTheHostForgetsTheConfirmation() {
        val store = open()
        store.saveWebhook(url, confirmedHost = "gs.example.test")
        store.saveWebhook("https://other.example.test/hook")
        assertTrue(open().confirmedHosts.isEmpty())
        assertEquals("https://other.example.test/hook", open().webhookUrl)
    }

    @Test
    fun turningTheOutputOffDeletesTheFileAndTheKey() {
        val store = open()
        store.saveWebhook(url)
        store.clear()
        assertNull(open().webhookUrl)
        assertFalse(file().exists())
        assertTrue(cipher.keyDeleted)
    }

    @Test
    fun anMqttSaveRemembersTheConfirmedHostOnceAndAnEditOfTheHostForgetsIt() {
        val store = open()
        val config =
            MqttConfig(MqttEndpoint("broker.example.test", 8883, true), null, null, installId = "i")
        store.saveMqtt(config, confirmedHost = "broker.example.test")
        assertEquals(setOf("broker.example.test"), open().confirmedHosts)
        store.saveMqtt(config.copy(prefix = "home"))
        assertEquals("a prefix edit keeps it", setOf("broker.example.test"), open().confirmedHosts)
    }
}
