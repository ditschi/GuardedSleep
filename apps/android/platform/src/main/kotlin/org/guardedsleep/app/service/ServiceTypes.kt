package org.guardedsleep.app.service

import android.annotation.SuppressLint
import android.content.pm.ServiceInfo

/**
 * The foreground service types of the monitor service (`parent-alerts` "Service type follows
 * setting and permission"). The parent holds `microphone` only while the adapt setting is on and
 * the permission is granted, so the microphone indicator and the privacy dashboard show a use only
 * for that.
 */
@SuppressLint("InlinedApi")
internal object ServiceTypes {
    /**
     * The parent keeps the link to the paired baby device; Google Play names a baby monitor as an
     * example of this type. Its precondition is `CHANGE_WIFI_MULTICAST_STATE` in the manifest.
     * https://developer.android.com/develop/background-work/services/fgs/service-types#connected-device
     */
    const val DEVICE = ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE
    const val MIC = ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE

    /** The parent's type for the setting and the permission as they are now. */
    fun parent(adaptOn: Boolean, micPermitted: Boolean): Int =
        if (adaptOn && micPermitted) DEVICE or MIC else DEVICE

    /** The type to switch a running service to, or null: unchanged, or an alert is in flight. */
    fun restartTarget(current: Int, wanted: Int, alertActive: Boolean): Int? =
        if (alertActive || wanted == current) null else wanted

    /** Starts with [wanted]; a refusal retries once with [base]. Returns the type that held. */
    fun startWithFallback(wanted: Int, base: Int, start: (Int) -> Unit): Int {
        try {
            start(wanted)
            return wanted
        } catch (e: SecurityException) {
            // The base type itself refused: nothing to fall back to, the caller shows the red
            // state.
            if (wanted == base) throw e
        }
        start(base)
        return base
    }
}
