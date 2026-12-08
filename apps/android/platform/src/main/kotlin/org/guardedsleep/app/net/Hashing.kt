package org.guardedsleep.app.net

import java.security.MessageDigest

/** Lower-case hex, two digits per byte. */
internal fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }

/** Lower-case hex SHA-256 of [bytes]. */
internal fun sha256Hex(bytes: ByteArray): String =
    MessageDigest.getInstance("SHA-256").digest(bytes).toHex()
