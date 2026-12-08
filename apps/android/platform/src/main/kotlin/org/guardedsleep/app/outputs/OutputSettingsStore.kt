package org.guardedsleep.app.outputs

import java.io.File
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.SealedJsonFile
import org.guardedsleep.app.pairing.SealedRead

/**
 * The stored output settings (design D8): the whole webhook URL, the MQTT broker settings, the
 * certificate pins and the hosts whose internet warning was confirmed, sealed in a file of their
 * own with a Keystore alias of their own, so clearing it never touches the pairing key.
 */
class OutputSettingsStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

    @get:Synchronized
    val webhookUrl: String?
        get() = load()?.url

    @get:Synchronized
    val confirmedHosts: Set<String>
        get() = load()?.hosts.orEmpty()

    /**
     * Saves the URL; confirmations of any other host are forgotten, an edit of the host asks again.
     * A pin survives only for the same scheme, host and port.
     */
    @Synchronized
    fun saveWebhook(url: String, confirmedHost: String? = null) {
        val old = load() ?: OutputSettings.EMPTY
        write(
            old.copy(url = url, hosts = old.hosts + setOfNotNull(confirmedHost))
                .keepingOnlyPinsOfSavedDestinations()
        )
    }

    /** The pinned leaf fingerprint (lower-case hex SHA-256) for [url]'s destination, or null. */
    @Synchronized fun pinFor(url: String): String? = load()?.pins?.get(destinationKey(url))

    /** Pins [sha256] for the saved webhook's destination; any other URL is ignored. */
    @Synchronized
    fun trustCertificate(url: String, sha256: String) {
        val key = destinationKey(url) ?: return
        val state = load()?.takeIf { it.url?.let(::destinationKey) == key } ?: return
        write(state.copy(pins = state.pins + (key to sha256.lowercase())))
    }

    /** The webhook turned off: its URL and pin go, the MQTT output stays. */
    @Synchronized
    fun clearWebhook() {
        val state = load() ?: return
        if (state.mqtt == null) clear()
        else write(state.copy(url = null).keepingOnlyPinsOfSavedDestinations())
    }

    /** Output turned off: the file and the key are deleted. */
    @Synchronized fun clear() = sealed.clear()

    internal fun write(s: OutputSettings) = sealed.write(s.toJson())

    internal fun load(): OutputSettings? =
        (sealed.read() as? SealedRead.Value)?.json?.let(OutputSettings::fromJson)

    companion object {
        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
