package org.guardedsleep.app.devsound

import javax.crypto.AEADBadTagException
import org.guardedsleep.app.pairing.PairingCipher

/**
 * Seals under [current] and still opens what [old] sealed before the store key moved to another
 * alias (an existing Keystore key cannot change its backing).
 */
class RekeyedCipher(
    private val current: PairingCipher,
    private val old: PairingCipher,
    /**
     * Asked before every use of [old], because a use creates a missing key. It throws when the
     * Keystore cannot tell: an answer of "no" lets the store delete the recording as lost.
     */
    private val oldKeyExists: () -> Boolean,
) : PairingCipher {
    override fun encrypt(plain: ByteArray): ByteArray = current.encrypt(plain)

    override fun decrypt(sealed: ByteArray): ByteArray =
        try {
            current.decrypt(sealed)
        } catch (e: AEADBadTagException) {
            if (!oldKeyExists()) throw e
            old.decrypt(sealed)
        }

    /** Both are tried, also when the first one stays. */
    override fun deleteKey(): Boolean = listOf(current, old).map { it.deleteKey() }.all { it }
}
