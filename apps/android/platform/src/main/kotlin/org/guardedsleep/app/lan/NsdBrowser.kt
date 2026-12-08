// aihealth: disable=primitive_obsession -- NSD hands over ports and error codes as integers
package org.guardedsleep.app.lan

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import java.net.InetAddress
import java.util.concurrent.Executor
import org.guardedsleep.app.net.MAX_PORT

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
        resolver.clear(manager)
        val listener = discovery ?: return
        discovery = null
        runCatching { manager?.stopServiceDiscovery(listener) }
    }

    private companion object {
        const val SERVICE_TYPE = "_guardedsleep._tcp."
    }
}

/**
 * The caps on what a rogue advertiser can make this device do: one resolution per service name per
 * browse, a bounded legacy queue and a few addresses per service.
 */
internal class FoundCaps {
    private val names = HashSet<String>()

    /** True the first time [name] is seen in this browse. */
    @Synchronized fun firstSighting(name: String): Boolean = names.add(name)

    fun hasQueueRoom(queued: Int): Boolean = queued < MAX_PENDING

    fun <T> addresses(all: List<T>): List<T> = all.take(MAX_ADDRESSES)

    @Synchronized fun reset() = names.clear()

    companion object {
        const val MAX_PENDING = 32
        const val MAX_ADDRESSES = 4
    }
}

/**
 * Resolves found services one at a time: `resolveService` allows one pending call on older APIs,
 * API 34 and newer use the service-info callback, which needs no queue.
 */
private class SerialResolver {
    private val pending = ArrayDeque<Pair<NsdServiceInfo, (LanAddress) -> Unit>>()
    private val caps = FoundCaps()
    private val watchers = HashSet<Any>()
    private var busy = false

    // Bumped by clear(): a callback of an earlier browse sees another number and reports nothing.
    private var generation = 0

    @Synchronized
    fun resolve(nsd: NsdManager, info: NsdServiceInfo, onFound: (LanAddress) -> Unit) {
        if (!caps.firstSighting(info.serviceName.orEmpty())) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            watch(nsd, info, onFound)
            return
        }
        if (!caps.hasQueueRoom(pending.size)) return
        pending.addLast(info to onFound)
        next(nsd)
    }

    @Synchronized
    fun clear(nsd: NsdManager?) {
        generation++
        pending.clear()
        caps.reset()
        busy = false
        unregisterAll(nsd)
    }

    @android.annotation.SuppressLint("NewApi") // watchers only exist on API 34 and newer
    private fun unregisterAll(nsd: NsdManager?) {
        watchers.forEach { w ->
            (w as? NsdManager.ServiceInfoCallback)?.let {
                runCatching { nsd?.unregisterServiceInfoCallback(it) }
            }
        }
        watchers.clear()
    }

    private fun next(nsd: NsdManager) {
        if (busy) return
        val (info, onFound) = pending.removeFirstOrNull() ?: return
        busy = true
        val gen = generation
        val done = {
            synchronized(this) { if (gen == generation) busy = false }
            if (gen == generation) next(nsd)
        }
        @Suppress("DEPRECATION")
        runCatching {
            nsd.resolveService(
                info,
                object : NsdManager.ResolveListener {
                    override fun onResolveFailed(info: NsdServiceInfo, code: Int) = done()

                    override fun onServiceResolved(info: NsdServiceInfo) {
                        if (synchronized(this@SerialResolver) { gen == generation }) {
                            @Suppress("DEPRECATION") report(info.host, info.port, onFound)
                        }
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
        val gen = generation
        val callback =
            object : NsdManager.ServiceInfoCallback {
                override fun onServiceInfoCallbackRegistrationFailed(code: Int) = Unit

                override fun onServiceUpdated(updated: NsdServiceInfo) {
                    val current = synchronized(this@SerialResolver) { gen == generation }
                    if (current) {
                        caps.addresses(updated.hostAddresses).forEach {
                            report(it, updated.port, onFound)
                        }
                    }
                    synchronized(this@SerialResolver) { watchers.remove(this) }
                    runCatching { nsd.unregisterServiceInfoCallback(this) }
                }

                override fun onServiceLost() = Unit

                override fun onServiceInfoCallbackUnregistered() = Unit
            }
        watchers.add(callback)
        runCatching { nsd.registerServiceInfoCallback(info, inline, callback) }
            .onFailure { watchers.remove(callback) }
    }

    private fun report(host: InetAddress?, port: Int, onFound: (LanAddress) -> Unit) {
        // A zone suffix ("%wlan0") is not part of a literal the core accepts.
        val literal = host?.hostAddress?.substringBefore('%') ?: return
        if (port in 1..MAX_PORT) onFound(LanAddress(literal, port))
    }
}
