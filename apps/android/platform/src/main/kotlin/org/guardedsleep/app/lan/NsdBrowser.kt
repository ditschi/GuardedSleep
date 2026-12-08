// aihealth: disable=primitive_obsession -- NSD hands over ports and error codes as integers
package org.guardedsleep.app.lan

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import java.net.InetAddress
import java.util.concurrent.Executor

/**
 * Parent-side discovery of baby listeners (`add-offline-lan` 2.3): `_guardedsleep._tcp` through
 * [NsdManager]. It reports each resolved address once and never retries: rotation and budget are
 * the core's. TXT records are not read and nothing is logged.
 */
internal class NsdBrowser(context: Context) : LanBrowser {
    private val manager = context.applicationContext.getSystemService(NsdManager::class.java)
    private var discovery: NsdManager.DiscoveryListener? = null
    private val resolver = SerialResolver()

    @Synchronized
    override fun start(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) {
        stop()
        val nsd = manager ?: return onFailed()
        val listener =
            object : NsdManager.DiscoveryListener {
                override fun onServiceFound(info: NsdServiceInfo) =
                    resolver.resolve(nsd, info, onFound)

                override fun onServiceLost(info: NsdServiceInfo) = Unit

                override fun onDiscoveryStarted(type: String) = Unit

                override fun onDiscoveryStopped(type: String) = Unit

                override fun onStartDiscoveryFailed(type: String, code: Int) = onFailed()

                override fun onStopDiscoveryFailed(type: String, code: Int) = Unit
            }
        runCatching { nsd.discoverServices(SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, listener) }
            .onSuccess { discovery = listener }
            .onFailure { onFailed() }
    }

    @Synchronized
    override fun stop() {
        resolver.clear()
        val listener = discovery ?: return
        discovery = null
        runCatching { manager?.stopServiceDiscovery(listener) }
    }

    private companion object {
        const val SERVICE_TYPE = "_guardedsleep._tcp."
    }
}

/**
 * Resolves found services one at a time: `resolveService` allows one pending call on older APIs,
 * API 34 and newer use the service-info callback, which needs no queue.
 */
private class SerialResolver {
    private val pending = ArrayDeque<Pair<NsdServiceInfo, (LanAddress) -> Unit>>()
    private var busy = false

    @Synchronized
    fun resolve(nsd: NsdManager, info: NsdServiceInfo, onFound: (LanAddress) -> Unit) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            watch(nsd, info, onFound)
            return
        }
        pending.addLast(info to onFound)
        next(nsd)
    }

    @Synchronized
    fun clear() {
        pending.clear()
        busy = false
    }

    private fun next(nsd: NsdManager) {
        if (busy) return
        val (info, onFound) = pending.removeFirstOrNull() ?: return
        busy = true
        val done = {
            synchronized(this) { busy = false }
            next(nsd)
        }
        @Suppress("DEPRECATION")
        runCatching {
            nsd.resolveService(
                info,
                object : NsdManager.ResolveListener {
                    override fun onResolveFailed(info: NsdServiceInfo, code: Int) = done()

                    override fun onServiceResolved(info: NsdServiceInfo) {
                        @Suppress("DEPRECATION") report(info.host, info.port, onFound)
                        done()
                    }
                },
            )
        }
            .onFailure { done() }
    }

    @android.annotation.SuppressLint("NewApi") // guarded by the SDK_INT check in resolve
    private fun watch(nsd: NsdManager, info: NsdServiceInfo, onFound: (LanAddress) -> Unit) {
        val inline = Executor { it.run() }
        val callback =
            object : NsdManager.ServiceInfoCallback {
                override fun onServiceInfoCallbackRegistrationFailed(code: Int) = Unit

                override fun onServiceUpdated(updated: NsdServiceInfo) {
                    updated.hostAddresses.forEach { report(it, updated.port, onFound) }
                    runCatching { nsd.unregisterServiceInfoCallback(this) }
                }

                override fun onServiceLost() = Unit

                override fun onServiceInfoCallbackUnregistered() = Unit
            }
        runCatching { nsd.registerServiceInfoCallback(info, inline, callback) }
    }

    private fun report(host: InetAddress?, port: Int, onFound: (LanAddress) -> Unit) {
        // A zone suffix ("%wlan0") is not part of a literal the core accepts.
        val literal = host?.hostAddress?.substringBefore('%') ?: return
        if (port in 1..MAX_PORT) onFound(LanAddress(literal, port))
    }

    private companion object {
        const val MAX_PORT = 65_535
    }
}
