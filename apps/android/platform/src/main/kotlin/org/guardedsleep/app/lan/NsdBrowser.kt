// aihealth: disable=primitive_obsession -- NSD hands over ports and error codes as integers
package org.guardedsleep.app.lan

import android.content.Context
import android.content.res.Configuration
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import java.net.InetAddress
import java.util.concurrent.Executor
import kotlin.concurrent.thread
import org.guardedsleep.app.net.MAX_PORT

/**
 * Parent-side discovery of baby listeners (`add-offline-lan` 2.3): `_guardedsleep._tcp` through
 * [NsdManager]. Rotation and budget are the core's; only an unanswered or failed resolve is tried
 * again. TXT records are not read and nothing is logged.
 */
internal class NsdBrowser(context: Context) : LanBrowser {
    private val manager = context.applicationContext.getSystemService(NsdManager::class.java)
    private var discovery: NsdManager.DiscoveryListener? = null
    private val resolver = SerialResolver(manager?.let { resolveClients(context, it) }, silent)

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

        private var clients: RenewableClient<NsdManager>? = null

        // Both live as long as the process, see their classes.
        val silent = SilentNames()

        @Synchronized
        fun resolveClients(context: Context, first: NsdManager): RenewableClient<NsdManager> {
            val app = context.applicationContext
            return clients
                ?: RenewableClient(first, clientBuilder) { freshNsdManager(app) }
                    .also { clients = it }
        }
    }
}

// Off the main thread; a short-lived thread per new client, of which there are few.
private val clientBuilder = Executor {
    thread(name = "gs-nsd-client", isDaemon = true) { it.run() }
}

// System services are cached per context, so only another context gives another client.
internal fun freshNsdManager(app: Context): NsdManager? =
    app.createConfigurationContext(Configuration(app.resources.configuration))
        .getSystemService(NsdManager::class.java)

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
 * Resolves found services through a [ResolveQueue]: `resolveService` allows one pending call on
 * older APIs, API 34 and newer use the service-info callback, which needs no queue ([WatchSet]).
 */
private class SerialResolver(
    private val clients: RenewableClient<NsdManager>?,
    silent: SilentNames,
) {
    private class Found(
        val nsd: NsdManager,
        val info: NsdServiceInfo,
        val onFound: (LanAddress) -> Unit,
    )

    private val caps = FoundCaps()
    private val timers = Handler(Looper.getMainLooper())
    private val delayer = Delayer { delayMs, run ->
        val timer = Runnable(run)
        timers.postDelayed(timer, delayMs)
        val cancel = { timers.removeCallbacks(timer) }
        cancel
    }
    private val watches = WatchSet<Found>(delayer, ::watchOne)
    private val queue =
        ResolveQueue<Found>(
            caps,
            delayer,
            { done -> clients?.renew(done) ?: done() },
            silent,
            ::resolveOne,
        )

    @Synchronized
    fun resolve(nsd: NsdManager, info: NsdServiceInfo, onFound: (LanAddress) -> Unit) {
        val name = info.serviceName.orEmpty()
        if (!caps.firstSighting(name)) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            watches.watch(Found(nsd, info, onFound))
            return
        }
        queue.offer(Found(nsd, info, onFound), ServiceName(name))
    }

    @Synchronized
    fun clear() {
        watches.clear()
        queue.clear()
        caps.reset()
    }

    private fun resolveOne(found: Found, answer: ResolveAnswer) {
        @Suppress("DEPRECATION")
        (clients?.current ?: found.nsd).resolveService(
            found.info,
            object : NsdManager.ResolveListener {
                override fun onResolveFailed(info: NsdServiceInfo, code: Int) {
                    val busy = code == NsdManager.FAILURE_ALREADY_ACTIVE
                    answer.failed(if (busy) ResolveFailure.BUSY else ResolveFailure.OTHER)
                }

                override fun onServiceResolved(info: NsdServiceInfo) {
                    if (answer.resolved()) {
                        @Suppress("DEPRECATION") report(info.host, info.port, found.onFound)
                    }
                }
            },
        )
    }

    @android.annotation.SuppressLint("NewApi") // watches only exist on API 34 and newer
    private fun watchOne(found: Found, events: WatchEvents): () -> Unit {
        val inline = Executor { it.run() }
        val callback =
            object : NsdManager.ServiceInfoCallback {
                override fun onServiceInfoCallbackRegistrationFailed(code: Int) = events.failed()

                override fun onServiceUpdated(updated: NsdServiceInfo) {
                    if (!events.answered()) return
                    caps.addresses(updated.hostAddresses).forEach {
                        report(it, updated.port, found.onFound)
                    }
                }

                override fun onServiceLost() = Unit

                override fun onServiceInfoCallbackUnregistered() = Unit
            }
        found.nsd.registerServiceInfoCallback(found.info, inline, callback)
        return { found.nsd.unregisterServiceInfoCallback(callback) }
    }

    private fun report(host: InetAddress?, port: Int, onFound: (LanAddress) -> Unit) {
        // A zone suffix ("%wlan0") is not part of a literal the core accepts.
        val literal = host?.hostAddress?.substringBefore('%') ?: return
        if (port in 1..MAX_PORT) onFound(LanAddress(literal, port))
    }
}
