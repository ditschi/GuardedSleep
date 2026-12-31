package org.guardedsleep.app.service

import android.Manifest
import android.annotation.SuppressLint
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.link.MonitorHost
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.platformServices

/**
 * Keeps monitoring alive in the background. The baby runs as a `microphone` foreground service, the
 * parent as `connectedDevice`; both hold a partial wake lock because the core's timers must keep
 * ticking with the screen off. Both are sticky: the parent resumes from the stored pairing. A baby
 * restarted by the OS cannot start a microphone service from the background (Android 14+), so it
 * posts a "Tap to resume monitoring" notification instead (ADR-017 §9).
 */
class MonitorService : Service() {
    private var wakeLock: PowerManager.WakeLock? = null
    private var scope: CoroutineScope? = null
    private var wifiLock: WifiManager.WifiLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        stopping = false
        val graph = platformServices()
        val persisted = graph.settings.current
        val role = persisted.role
        if (role == null || shouldStop(intent, persisted.monitoringActive)) {
            stopSelf()
            return START_NOT_STICKY
        }
        val notifier =
            StatusNotifier(this, graph.entryPoints) { graph.settings.current.settings.language }
        if (!enterForeground(role, notifier)) {
            stopSelf()
            return START_NOT_STICKY
        }
        getSystemService(NotificationManager::class.java).cancel(StatusNotifier.ID_RESUME)
        acquireWifiLock()
        holdWakeLock()
        when (graph.controller.ensureRun()) {
            LinkController.EnsureRun.RUNNING -> started(role, notifier)
            LinkController.EnsureRun.NO_PAIRING -> pairingUnavailable(role, notifier)
            // One bounded retry: the Keystore may still be busy right after boot or unlock.
            LinkController.EnsureRun.UNREADABLE ->
                retry.postDelayed({ retryEnsureRun(role, notifier) }, PAIRING_RETRY_MS)
        }
        return if (stopping) START_NOT_STICKY else START_STICKY
    }

    private fun shouldStop(intent: Intent?, monitoringActive: Boolean): Boolean =
        intent?.action == ACTION_STOP || !monitoringActive

    /**
     * Goes to the foreground; false when Android refuses (the baby posts a "Tap to resume"
     * notification, and the controller shows the red state).
     */
    private fun enterForeground(role: Role, notifier: StatusNotifier): Boolean {
        try {
            val wanted = foregroundType(role)
            // A refused microphone type is no reason to stop monitoring: the base type holds.
            currentType =
                ServiceTypes.startWithFallback(wanted, ServiceTypes.DEVICE) { type ->
                    ServiceCompat.startForeground(
                        this,
                        StatusNotifier.ID_STATUS,
                        notifier.build(role, LinkUi(), reminderLine()),
                        type,
                    )
                }
        } catch (e: Exception) {
            reportNotRunning("fgs_${e.javaClass.simpleName}", role, notifier)
            return false
        }
        return true
    }

    private fun holdWakeLock() {
        if (wakeLock?.isHeld == true) return
        wakeLock =
            getSystemService(PowerManager::class.java)
                .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "GuardedSleep:monitor")
                // No timeout: the lock lives exactly as long as this foreground service (released
                // in onDestroy) and the core's timers must tick through the whole night.
                .apply { @SuppressLint("WakelockTimeout") acquire() }
    }

    private fun retryEnsureRun(role: Role, notifier: StatusNotifier) {
        val result = platformServices().controller.ensureRun()
        if (result == LinkController.EnsureRun.RUNNING) started(role, notifier)
        else pairingUnavailable(role, notifier)
    }

    /** The dev collection reminder; null in builds without the collector (D26). */
    private fun reminderLine(): String? = runCatching {
        platformServices().devSound?.reminderLine(this)
    }
        .getOrNull()

    private var stopping = false
    private val retry = Handler(Looper.getMainLooper())

    private fun started(role: Role, notifier: StatusNotifier) {
        platformServices().controller.onServiceRunning(true)
        observe(role, notifier)
    }

    /** The service cannot run: logged, the baby offers "Tap to resume", the red state shows. */
    private fun reportNotRunning(reason: String, role: Role, notifier: StatusNotifier) {
        PocLog.event("failed", "reason" to reason)
        if (role == Role.BABY) {
            getSystemService(NotificationManager::class.java)
                .notify(StatusNotifier.ID_RESUME, notifier.resumePrompt())
        }
        platformServices().controller.onServiceRunning(false)
    }

    /**
     * Monitoring is on but there is no pairing to run: the same visible outcome as a refused
     * foreground service (parent alarm, baby resume prompt), then the service ends instead of
     * holding a notification that claims to monitor.
     */
    private fun pairingUnavailable(role: Role, notifier: StatusNotifier) {
        reportNotRunning("pairing_unavailable", role, notifier)
        stopping = true
        stopSelf()
    }

    // The constants are compile-time ints and the manifest declares the same bits, so the API 29
    // subset check passes; API 26-28 ignore the type.
    @SuppressLint("InlinedApi")
    private fun foregroundType(role: Role): Int =
        if (role == Role.BABY) ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
        else ServiceTypes.parent(adaptOn = adaptOn(), micPermitted = micPermitted())

    private var currentType = 0

    private fun adaptOn() = platformServices().settings.current.settings.adaptStartVolume

    private fun micPermitted() =
        checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

    /**
     * The parent's type follows setting and permission (`parent-alerts`): a change is applied by
     * re-entering the foreground with the new type, never while an alert is in flight (the restart
     * would cut it); the next emission after the alert applies it.
     */
    private fun retype(notifier: StatusNotifier) {
        val controller = platformServices().controller
        val target =
            ServiceTypes.restartTarget(
                currentType,
                foregroundType(Role.PARENT),
                controller.parent.value.noiseAlertActive,
            ) ?: return
        try {
            currentType =
                ServiceTypes.startWithFallback(target, ServiceTypes.DEVICE) { type ->
                    ServiceCompat.startForeground(
                        this,
                        StatusNotifier.ID_STATUS,
                        notifier.build(Role.PARENT, controller.parent.value.link, reminderLine()),
                        type,
                    )
                }
        } catch (_: Exception) {
            // Keep the type that runs; the setting still works through the measurer's own checks.
        }
    }

    /** Keeps Wi-Fi at full speed with the screen off, so the link does not stall in power save. */
    private fun acquireWifiLock() {
        if (wifiLock?.isHeld == true) return
        val mode =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q)
                WifiManager.WIFI_MODE_FULL_LOW_LATENCY
            else @Suppress("DEPRECATION") WifiManager.WIFI_MODE_FULL_HIGH_PERF
        wifiLock =
            applicationContext
                .getSystemService(WifiManager::class.java)
                ?.createWifiLock(mode, "GuardedSleep:wifi")
                ?.apply {
                    setReferenceCounted(false)
                    runCatching { acquire() }
                }
    }

    private fun observe(role: Role, notifier: StatusNotifier) {
        scope?.cancel()
        val s = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate).also { scope = it }
        val controller = platformServices().controller
        val nm = getSystemService(NotificationManager::class.java)
        val hook = platformServices().devSound.takeIf { role == Role.BABY }
        val link = if (role == Role.PARENT) controller.parent.map { it.link } else flowOf(LinkUi())
        // Release baby builds have no hook and a constant link: nothing to update, as on main.
        if (role == Role.PARENT || hook != null) {
            s.launch {
                statusUpdates(link, hook?.reminder ?: flowOf(false)).collect {
                    val line = if (it.reminder) reminderLine() else null
                    nm.notify(StatusNotifier.ID_STATUS, notifier.build(role, it.link, line))
                }
            }
        }
        if (hook != null) sweepHourly(hook, s)
        if (role == Role.PARENT) {
            s.launch {
                combine(
                        controller.settings.map { it.adaptStartVolume }.distinctUntilChanged(),
                        controller.parent.map { it.noiseAlertActive }.distinctUntilChanged(),
                        controller.foregrounds,
                    ) { _, _, _ ->
                    }
                    .collect { retype(notifier) }
            }
        }
        s.launch {
            controller.app
                .map { it.monitoring }
                .distinctUntilChanged()
                .collect { monitoring ->
                    if (!monitoring) stopSelf()
                }
        }
    }

    /** Dev builds, baby: retention, cap and export expiry are swept hourly. */
    private fun sweepHourly(hook: DevSoundHook, s: CoroutineScope) {
        s.launch(Dispatchers.IO) {
            while (true) {
                runCatching { hook.sweep() }
                delay(SWEEP_MS)
            }
        }
    }

    override fun onDestroy() {
        retry.removeCallbacksAndMessages(null)
        scope?.cancel()
        scope = null
        wakeLock?.takeIf { it.isHeld }?.release()
        wakeLock = null
        wifiLock?.takeIf { it.isHeld }?.release()
        wifiLock = null
        // Unexpected ends (system stop) show as the red state; a deliberate stop clears the flag
        // first.
        platformServices().controller.onServiceRunning(false)
        PocLog.event("service_stopped")
        super.onDestroy()
    }

    companion object {
        const val ACTION_STOP = "org.guardedsleep.app.STOP"
        private const val PAIRING_RETRY_MS = 5_000L
        private const val SWEEP_MS = 3_600_000L
    }
}

class ServiceLauncher(private val context: Context) : MonitorHost {
    override fun start() {
        // May throw (started from the background); LinkController turns that into the red state.
        ContextCompat.startForegroundService(context, Intent(context, MonitorService::class.java))
    }

    override fun stop() {
        context.stopService(Intent(context, MonitorService::class.java))
    }
}
