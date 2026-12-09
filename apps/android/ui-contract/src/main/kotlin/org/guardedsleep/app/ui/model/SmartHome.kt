package org.guardedsleep.app.ui.model

/*
 * Settings > Smart home models (`alert-outputs`), split out of UiContract.kt by responsibility.
 * The web client mirrors them in `apps/web/src/lib/contract/smart-home.ts`.
 */

/**
 * Settings › Smart home: what is saved (the password of the broker never prints) and the status.
 * [lastFailureWallMs] is the wall time of the first alert event that failed all its tries, until a
 * later event or a test event is delivered (then null).
 */
data class SmartHomeUi(
    val webhookUrl: String? = null,
    val mqtt: MqttEntry? = null,
    val mqttPasswordSaved: Boolean = false,
    val lastFailureWallMs: Long? = null,
    /** This device holds a parent pairing; the Smart home screen shows only then. */
    val available: Boolean = false,
) {
    // The URL may carry a token and the broker a login: neither reaches a log.
    override fun toString(): String = "SmartHomeUi(<redacted>)"
}

/** The MQTT broker fields; an empty [password] keeps the saved one while host and user stay. */
data class MqttEntry(
    val host: String = "",
    val port: Int = DEFAULT_TLS_PORT,
    val tls: Boolean = true,
    val user: String = "",
    val password: String = "",
    val prefix: String = DEFAULT_PREFIX,
    val discovery: Boolean = true,
) {
    override fun toString(): String = "MqttEntry(<redacted>)"

    companion object {
        const val DEFAULT_TLS_PORT = 8883
        const val DEFAULT_CLEAR_PORT = 1883
        const val DEFAULT_PREFIX = "guardedsleep"
    }
}

/** One of the two smart home outputs. */
enum class SmartHomeTarget {
    WEBHOOK,
    MQTT,
}

/** Why a destination was not saved; each has its own text. */
enum class SmartHomeRefusal {
    INVALID_ADDRESS,
    NOT_REACHABLE,
    INTERNET_IN_CLEAR,
    LOOPBACK,
}

/** Outcome of saving a smart home output. */
sealed interface SmartHomeSaveResult {
    data object Saved : SmartHomeSaveResult

    /** Saved only after the parent confirms that alerts leave the home network toward [host]. */
    data class NeedsWarning(val host: String) : SmartHomeSaveResult

    data class Refused(val reason: SmartHomeRefusal) : SmartHomeSaveResult
}

/** Why a test event failed; each has its own text. */
enum class SmartHomeFailure {
    NOT_REACHABLE,
    TIMEOUT,
    NOT_LOCAL_NOT_ENCRYPTED,
    CERTIFICATE_ERROR,
    CERTIFICATE_UNTRUSTED,
    CERTIFICATE_CHANGED,
    REJECTED,
}

/**
 * The result of "Send test event" for one output. [fingerprint] (SHA-256, lower-case hex) is set
 * for an untrusted or changed certificate: the screen shows it with "Trust this certificate".
 */
data class SmartHomeTestOutcome(
    val target: SmartHomeTarget,
    val failure: SmartHomeFailure? = null,
    val fingerprint: String? = null,
) {
    val delivered: Boolean
        get() = failure == null
}
