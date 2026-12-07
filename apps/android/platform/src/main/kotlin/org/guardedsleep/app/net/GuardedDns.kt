package org.guardedsleep.app.net

import java.net.InetAddress
import java.net.UnknownHostException
import okhttp3.Dns

/**
 * Resolves through [upstream] and returns the addresses only when [policy] allows every one of
 * them; one disallowed address refuses the whole set. OkHttp calls this at each new connection and
 * connects to the returned addresses alone, so the check and the connect see the same answer.
 */
internal class GuardedDns(private val policy: AddressPolicy, private val upstream: Dns) : Dns {
    override fun lookup(hostname: String): List<InetAddress> {
        val addresses = upstream.lookup(hostname)
        if (addresses.isEmpty()) throw UnknownHostException(hostname)
        val classes = addresses.map { AddressClassifier.classify(it) }
        val refused =
            when (policy) {
                AddressPolicy.LanOnly -> classes.any { !it.isLanOnly }.let { it to false }
                is AddressPolicy.AlertOutput -> alertOutput(policy, classes)
            }
        if (refused.first) throw AddressRefusedException(hostname, needsWarning = refused.second)
        return addresses
    }

    /** Refused? and whether the parent could lift it by confirming the warning. */
    private fun alertOutput(
        policy: AddressPolicy.AlertOutput,
        classes: List<HostClass>,
    ): Pair<Boolean, Boolean> {
        if (classes.all { it.isLocal }) return false to false
        if (!policy.encrypted) return true to false
        val needsWarning = policy.savedLocal && !policy.warningConfirmed
        return needsWarning to needsWarning
    }
}
