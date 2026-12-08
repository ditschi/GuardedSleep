package org.guardedsleep.app.outputs

import java.net.InetAddress
import okhttp3.Dns

/** A resolver that answers every name with the given literal [address]es (no lookup happens). */
fun dnsTo(vararg address: String): Dns = Dns { address.map { InetAddress.getByName(it) } }
