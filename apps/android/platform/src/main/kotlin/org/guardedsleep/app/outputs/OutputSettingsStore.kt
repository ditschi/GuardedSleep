package org.guardedsleep.app.outputs

import java.io.File
import java.net.URI
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.SealedJsonFile
import org.guardedsleep.app.pairing.SealedRead
import org.json.JSONArray
import org.json.JSONObject

/**
 * The stored output settings (design D8): the whole webhook URL and the hosts whose internet
 * warning was confirmed, sealed in a file of their own with a Keystore alias of their own, so
 * clearing it never touches the pairing key.
 */
class OutputSettingsStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

    @get:Synchronized
    val webhookUrl: String?
        get() = load()?.first

    @get:Synchronized
    val confirmedHosts: Set<String>
        get() = load()?.second.orEmpty()

    /**
     * Saves the URL; confirmations of any other host are forgotten, an edit of the host asks again.
     */
    @Synchronized
    fun saveWebhook(url: String, confirmedHost: String? = null) {
        val host = hostOf(url)
        val kept = (load()?.second.orEmpty() + setOfNotNull(confirmedHost)).filter { it == host }
        sealed.write(JSONObject().put("u", url).put("h", JSONArray(kept)))
    }

    /** The pinned leaf fingerprint (lower-case hex SHA-256) for [url]'s destination, or null. */
    @Synchronized fun pinFor(url: String): String? = null

    /** Pins [sha256] for [url]'s destination (scheme, host, port); editing any of them drops it. */
    @Synchronized
    fun trustCertificate(url: String, sha256: String) {
        // Stub (slice 5, red): the pin is not stored yet.
    }

    /** Output turned off: the file and the key are deleted. */
    @Synchronized fun clear() = sealed.clear()

    private fun load(): Pair<String, Set<String>>? {
        val o = (sealed.read() as? SealedRead.Value)?.json ?: return null
        val hosts = o.optJSONArray("h") ?: JSONArray()
        return o.getString("u") to (0 until hosts.length()).map { hosts.getString(it) }.toSet()
    }

    private fun hostOf(url: String): String? = runCatching { URI(url).host }.getOrNull()

    companion object {
        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
