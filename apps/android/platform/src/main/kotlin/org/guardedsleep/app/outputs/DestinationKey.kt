package org.guardedsleep.app.outputs

import okhttp3.HttpUrl.Companion.toHttpUrlOrNull

/**
 * The key of a pin (design D7): `scheme://host:port` with the default port filled in, so editing
 * the scheme, host or port gives another destination. Null for a URL that does not parse.
 */
fun destinationKey(url: String): String? =
    url.toHttpUrlOrNull()?.let { "${it.scheme}://${it.host}:${it.port}" }

/**
 * The host of a webhook URL as the sender compares it (OkHttp's normalised form: lower case, an
 * IPv6 literal without brackets), so a confirmed warning matches at send time. Null for a bad URL.
 */
internal fun hostOf(url: String): String? = url.toHttpUrlOrNull()?.host

/** The key of an MQTT broker's pin (design D7): `mqtts://host:port`, or `mqtt://` in clear. */
fun mqttDestinationKey(endpoint: MqttEndpoint): String =
    "${if (endpoint.tls) "mqtts" else "mqtt"}://${endpoint.host}:${endpoint.port}"
