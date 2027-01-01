package org.guardedsleep.app.pairing

import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Seals the pairing file. Abstracted so JVM tests can use a fake without AndroidKeyStore. */
interface PairingCipher {
    fun encrypt(plain: ByteArray): ByteArray

    fun decrypt(sealed: ByteArray): ByteArray

    /**
     * Removes the key itself, so a copied file can never be decrypted again. True when no key is
     * left.
     */
    fun deleteKey(): Boolean
}

internal const val GCM_TRANSFORMATION = "AES/GCM/NoPadding"
internal const val GCM_IV_BYTES = 12
internal const val GCM_TAG_BITS = 128

/**
 * Opens `iv || ciphertext` as written by both pairing ciphers (AES-256-GCM, 96-bit IV first). The
 * length check runs before [key] is asked for, so a truncated or empty file never touches (or
 * creates a key in) the Keystore.
 */
internal fun gcmOpen(key: () -> SecretKey, sealed: ByteArray): ByteArray {
    require(sealed.size > GCM_IV_BYTES) { "sealed data too short" }
    val cipher = Cipher.getInstance(GCM_TRANSFORMATION)
    cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(GCM_TAG_BITS, sealed, 0, GCM_IV_BYTES))
    return cipher.doFinal(sealed, GCM_IV_BYTES, sealed.size - GCM_IV_BYTES)
}

/**
 * AES-256-GCM with a non-exportable AndroidKeyStore key, in StrongBox when the device has it.
 * [preferStrongBox] false asks for the ordinary Keystore backing: StrongBox is slow, too slow for
 * bulk data. It counts only when the key is created; an existing key keeps its backing.
 */
class KeystorePairingCipher(
    private val alias: String = KEY_ALIAS,
    private val preferStrongBox: Boolean = true,
) : PairingCipher {
    override fun encrypt(plain: ByteArray): ByteArray {
        val cipher = Cipher.getInstance(GCM_TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, key())
        return cipher.iv + cipher.doFinal(plain)
    }

    override fun decrypt(sealed: ByteArray): ByteArray = gcmOpen(::key, sealed)

    override fun deleteKey(): Boolean = runCatching {
        keyStore().apply { deleteEntry(alias) }.containsAlias(alias).not()
    }
        .getOrDefault(false)

    /**
     * Whether the key exists; never creates it. Throws when the Keystore cannot tell right now
     * (`containsAlias` would report that as a missing key).
     */
    fun hasKey(): Boolean = keyStore().getKey(alias, null) != null

    private fun keyStore(): KeyStore = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }

    private fun key(): SecretKey {
        (keyStore().getKey(alias, null) as? SecretKey)?.let {
            return it
        }
        if (preferStrongBox && Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                return generate(strongBox = true)
            } catch (_: StrongBoxUnavailableException) {
                // Fall through to the TEE-backed key.
            }
        }
        return generate(strongBox = false)
    }

    private fun generate(strongBox: Boolean): SecretKey {
        val spec =
            KeyGenParameterSpec.Builder(
                    alias,
                    KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
                )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .apply {
                    if (strongBox && Build.VERSION.SDK_INT >= Build.VERSION_CODES.P)
                        setIsStrongBoxBacked(true)
                }
                .build()
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
            .apply { init(spec) }
            .generateKey()
    }

    companion object {
        const val KEY_ALIAS = "gs_pairing_v1"
        private const val ANDROID_KEYSTORE = "AndroidKeyStore"
    }
}
