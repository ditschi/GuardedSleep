package org.guardedsleep.app.outputs

import java.io.File
import org.guardedsleep.app.pairing.PairingCipher

/**
 * The stored output settings (design D8): the whole webhook URL and the internet hosts whose
 * warning was confirmed, sealed in a file of their own with a Keystore alias of their own. Red stub
 * of slice 4.4: keeps nothing on disk.
 */
class OutputSettingsStore(
    @Suppress("unused") file: File,
    @Suppress("unused") cipher: PairingCipher,
) {
    var webhookUrl: String? = null

    var confirmedHosts: Set<String> = emptySet()
        private set

    /** Saves the URL; an edit that changes scheme, host or port forgets the confirmations. */
    fun saveWebhook(url: String, confirmedHost: String? = null) {
        webhookUrl = url
        confirmedHosts = setOfNotNull(confirmedHost)
    }

    /** Output turned off: the URL and the confirmations are deleted with the file. */
    fun clear() {
        webhookUrl = null
        confirmedHosts = emptySet()
    }

    companion object {
        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
