package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.Role

/**
 * Tracks whether the foreground service that keeps monitoring alive is up. A refusal or an
 * unexpected end is visible (red state, parent alarm), never swallowed.
 */
internal class ForegroundGuard(
    private val host: MonitorHost,
    private val alerts: AlertSink,
    private val settingsRepo: SettingsRepository,
    private val onChanged: () -> Unit,
) {
    private enum class State {
        UNKNOWN,
        RUNNING,
        LOST,
    }

    @Volatile private var state = State.UNKNOWN

    val lost: Boolean
        get() = state == State.LOST

    /** Asks for the foreground service. */
    fun start() {
        state = State.UNKNOWN
        try {
            host.start()
        } catch (e: Exception) {
            PocLog.event("failed", "reason" to "fgs_start_${e.javaClass.simpleName}")
            onServiceRunning(false)
        }
    }

    /** A deliberate stop: forget the state, tell the parent alarm, end the service. */
    fun stop() {
        state = State.UNKNOWN
        onChanged()
        publishAlert()
        host.stop()
    }

    /** MonitorService reports whether it is in the foreground. */
    fun onServiceRunning(running: Boolean) {
        // A deliberate stop also ends the service; only an unexpected end counts.
        if (!running && !settingsRepo.current.monitoringActive) return
        state = if (running) State.RUNNING else State.LOST
        onChanged()
        publishAlert()
    }

    fun publishAlert() {
        val lost = lost && settingsRepo.current.monitoringActive
        // Only the parent sounds an alarm; the baby unit never makes a sound.
        if (settingsRepo.current.role == Role.PARENT) alerts.backgroundProtection(lost)
    }
}
