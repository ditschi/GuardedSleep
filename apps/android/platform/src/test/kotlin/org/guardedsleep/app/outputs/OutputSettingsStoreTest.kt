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
}
