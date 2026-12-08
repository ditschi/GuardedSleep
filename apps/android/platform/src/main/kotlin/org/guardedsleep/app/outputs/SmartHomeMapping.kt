package org.guardedsleep.app.outputs

import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.SmartHomeFailure
import org.guardedsleep.app.ui.model.SmartHomeRefusal

private val PORTS = 1..65535

/** The saved config for this screen entry, or null when host, port or prefix are unusable. */
internal fun MqttEntry.toConfig(old: MqttConfig?, newInstallId: () -> String): MqttConfig? {
    val host = host.trim().lowercase()
    val prefix = prefix.trim().ifEmpty { MqttTopics.DEFAULT_PREFIX }
    if (!isUsable(host, port, prefix)) return null
    val login = user.trim().takeIf { it.isNotEmpty() }
    // An empty password keeps the saved one while the host and the login stay.
    val kept = old?.takeIf { it.endpoint.host == host && it.user == login }?.password
    return MqttConfig(
        MqttEndpoint(host, port, tls),
        login,
        password.ifEmpty { kept },
        prefix,
        discovery,
        old?.installId ?: newInstallId(),
    )
}

private fun isUsable(host: String, port: Int, prefix: String) =
    host.isNotEmpty() && port in PORTS && MqttTopics.isValidPrefix(prefix)

/** The entry the screen shows for a saved config; the password stays empty. */
internal fun MqttConfig.toEntry() =
    MqttEntry(endpoint.host, endpoint.port, endpoint.tls, user.orEmpty(), "", prefix, discovery)

internal fun RefusalReason.toUi() =
    when (this) {
        RefusalReason.InvalidUrl -> SmartHomeRefusal.INVALID_ADDRESS
        RefusalReason.NotReachable -> SmartHomeRefusal.NOT_REACHABLE
        RefusalReason.InternetInClear -> SmartHomeRefusal.INTERNET_IN_CLEAR
        RefusalReason.Loopback -> SmartHomeRefusal.LOOPBACK
    }

internal fun FailureReason.toUi() =
    when (this) {
        FailureReason.NotReachable -> SmartHomeFailure.NOT_REACHABLE
        FailureReason.Timeout -> SmartHomeFailure.TIMEOUT
        FailureReason.NotLocalNotEncrypted -> SmartHomeFailure.NOT_LOCAL_NOT_ENCRYPTED
        FailureReason.CertificateError -> SmartHomeFailure.CERTIFICATE_ERROR
        is FailureReason.CertificateUntrusted -> SmartHomeFailure.CERTIFICATE_UNTRUSTED
        is FailureReason.CertificateChanged -> SmartHomeFailure.CERTIFICATE_CHANGED
        is FailureReason.Rejected -> SmartHomeFailure.REJECTED
    }

/** The certificate fingerprint a user may be asked to trust, when the failure carries one. */
internal val FailureReason.fingerprint: String?
    get() =
        when (this) {
            is FailureReason.CertificateUntrusted -> sha256
            is FailureReason.CertificateChanged -> sha256
            else -> null
        }
