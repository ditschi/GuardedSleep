package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ReadinessIssue

/** Starts and stops the foreground service that keeps monitoring alive. */
interface MonitorHost {
    /**
     * Requests the foreground service; throws when Android refuses (the caller must make that
     * visible).
     */
    fun start()

    fun stop()
}

/** Reports when the default network changed or came back (the core retries immediately). */
interface NetworkWatcher {
    fun start(onAvailable: () -> Unit)

    fun stop()

    /** The default network's kind for the link rating; null when unknown. Never an address. */
    fun networkType(): uniffi.guardedsleep_core.NetworkType? = null
}

/** This device's battery as one read saw it; [plugged] is any power source (`EXTRA_PLUGGED`). */
data class OwnBattery(val pct: Int, val plugged: Boolean)

fun interface ReadinessProvider {
    fun check(): List<ReadinessIssue>

    /** The baby kiosk's battery reading; null when the system gives none. */
    fun ownBattery(): OwnBattery? = null

    /** The parent phone's own battery, shown next to the "plug it in" chip. */
    fun ownBatteryPct(): Int? = null

    /** "Keep Bluetooth": the connected Bluetooth output stops raising the readiness warning. */
    fun keepBluetooth() = Unit
}

/**
 * What the parent's talk button may do right now (`talk-back`: permission, unlocked device or the
 * monitor over the keyguard).
 */
interface TalkGate {
    fun micPermission(): Boolean

    fun talkAllowed(): Boolean

    companion object {
        /** No restriction: JVM tests and previews. */
        val Open =
            object : TalkGate {
                override fun micPermission() = true

                override fun talkAllowed() = true
            }
    }
}

/** The settings' "Play chime": the chime at the chosen level, outside a run. */
fun interface TalkChimePreview {
    fun play(pct: Int)
}
