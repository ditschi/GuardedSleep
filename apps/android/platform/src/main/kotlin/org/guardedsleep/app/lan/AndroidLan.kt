// aihealth: disable=primitive_obsession -- the factory takes the ports and the Android services the
// listener is built from
package org.guardedsleep.app.lan

import android.content.Context
import android.net.ConnectivityManager
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.net.wifi.WifiManager
import java.net.Inet4Address
import java.net.Inet6Address
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.net.PrivateAddressCheck

/** The real baby listener of the app, with Android's discovery, locks and address lookup. */
object AndroidLan {
    fun listener(context: Context, connections: GuardedConnections): LanListener {
        val app = context.applicationContext
        return LanListener(
            connections = connections,
            defaultPort = LanListener.DEFAULT_PORT,
            fallbackPort = LanListener.FALLBACK_PORT,
            peerAllowed = PrivateAddressCheck::isPrivateLiteral,
            hostAddress = { privateAddress(app) },
            advertiser = NsdAdvertiser(app),
            locks = WifiLocks(app),
            browser = NsdBrowser(app),
        )
    }

    /** The first RFC 1918 IPv4, else the first unique-local IPv6, of the active network. */
    private fun privateAddress(context: Context): String? {
        val cm = context.getSystemService(ConnectivityManager::class.java) ?: return null
        val network = cm.activeNetwork ?: return null
        val addresses = cm.getLinkProperties(network)?.linkAddresses.orEmpty().map { it.address }
        val candidates =
            addresses.filterIsInstance<Inet4Address>() + addresses.filterIsInstance<Inet6Address>()
        return candidates
            .map { it.hostAddress.orEmpty() }
            .firstOrNull {
                PrivateAddressCheck.isPrivateLiteral(it)
            }
    }
}

private class NsdAdvertiser(private val context: Context) : LanAdvertiser {
    private var listener: NsdManager.RegistrationListener? = null

    @Synchronized
    override fun start(name: String, port: Int) {
        stop()
        val manager = context.getSystemService(NsdManager::class.java) ?: return
        val info =
            NsdServiceInfo().apply {
                serviceName = name
                serviceType = SERVICE_TYPE
                setPort(port)
            }
        val l =
            object : NsdManager.RegistrationListener {
                override fun onServiceRegistered(info: NsdServiceInfo) = Unit

                override fun onRegistrationFailed(info: NsdServiceInfo, code: Int) = Unit

                override fun onServiceUnregistered(info: NsdServiceInfo) = Unit

                override fun onUnregistrationFailed(info: NsdServiceInfo, code: Int) = Unit
            }
        runCatching { manager.registerService(info, NsdManager.PROTOCOL_DNS_SD, l) }
            .onSuccess { listener = l }
    }

    @Synchronized
    override fun stop() {
        val l = listener ?: return
        listener = null
        val manager = context.getSystemService(NsdManager::class.java) ?: return
        runCatching { manager.unregisterService(l) }
    }

    private companion object {
        const val SERVICE_TYPE = "_guardedsleep._tcp."
    }
}

private class WifiLocks(context: Context) : LanLocks {
    private val wifi = context.getSystemService(WifiManager::class.java)
    private var wifiLock: WifiManager.WifiLock? = null
    private var multicast: WifiManager.MulticastLock? = null
    private var browseLock: WifiManager.MulticastLock? = null

    @Synchronized
    override fun acquireMulticast() {
        if (browseLock != null) return
        browseLock =
            wifi?.createMulticastLock("$TAG-browse")?.also {
                it.setReferenceCounted(false)
                it.acquire()
            }
    }

    @Synchronized
    override fun releaseMulticast() {
        browseLock?.let { if (it.isHeld) it.release() }
        browseLock = null
    }

    @Synchronized
    override fun acquire() {
        if (wifiLock != null) return
        val manager = wifi ?: return
        wifiLock =
            manager.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, TAG).also {
                it.setReferenceCounted(false)
                it.acquire()
            }
        multicast =
            manager.createMulticastLock(TAG).also {
                it.setReferenceCounted(false)
                it.acquire()
            }
    }

    @Synchronized
    override fun release() {
        wifiLock?.let { if (it.isHeld) it.release() }
        multicast?.let { if (it.isHeld) it.release() }
        wifiLock = null
        multicast = null
    }

    private companion object {
        const val TAG = "guardedsleep-lan"
    }
}
