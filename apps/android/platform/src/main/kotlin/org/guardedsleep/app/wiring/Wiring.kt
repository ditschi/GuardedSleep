package org.guardedsleep.app.wiring

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.settings.SettingsRepository

/**
 * Android components of the `app` module that platform notifications start. They are handed in
 * instead of imported, so `platform` never depends on UI code.
 */
interface EntryPoints {
    val mainActivity: Class<out Activity>
    /** Target of the ongoing notification: shows over the lock screen while a session runs. */
    val lockScreenEntry: Class<out Activity>
    val alertActivity: Class<out Activity>
    val alertActionReceiver: Class<out BroadcastReceiver>
}

/** Intent extras and actions shared by the alert notifications and the `app` components. */
object AlertIntents {
    const val EXTRA_KIND = "kind"
    const val KIND_NOISE = "noise"
    const val KIND_LINK = "link"

    const val ACTION_PAUSE = "org.guardedsleep.app.action.PAUSE"
    const val ACTION_CLAIM = "org.guardedsleep.app.action.CLAIM"
    const val ACTION_ACK = "org.guardedsleep.app.action.ACK"
    const val ACTION_LISTEN = "org.guardedsleep.app.action.LISTEN"
    const val ACTION_KEEP_TRYING = "org.guardedsleep.app.action.KEEP_TRYING"
    const val ACTION_STOP = "org.guardedsleep.app.action.STOP"
}

/** Whether a screen reader is active; it asks the core for the longer pause Undo window. */
object ScreenReader {
    fun active(context: android.content.Context): Boolean =
        (context.getSystemService(android.content.Context.ACCESSIBILITY_SERVICE)
                as? android.view.accessibility.AccessibilityManager)
            ?.isTouchExplorationEnabled == true
}

/** What the platform components (monitor service) need from the process-wide object graph. */
interface PlatformServices {
    val settings: SettingsRepository
    val controller: LinkController
    val entryPoints: EntryPoints

    /** Dev builds only (`spike-sound-classification`); null in alpha and release builds. */
    val devSound: DevSoundHook?
        get() = null
}

/** Implemented by the `Application` class of the `app` module. */
interface PlatformServicesProvider {
    val services: PlatformServices
}

fun Context.platformServices(): PlatformServices =
    (applicationContext as PlatformServicesProvider).services
