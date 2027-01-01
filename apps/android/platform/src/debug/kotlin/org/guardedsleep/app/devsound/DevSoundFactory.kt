package org.guardedsleep.app.devsound

import android.content.Context
import android.os.Build
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.guardedsleep.app.link.SystemClockSource
import org.guardedsleep.app.pairing.KeystorePairingCipher

/** Debug builds: the real collector. The release source set has a twin that returns null. */
object DevSoundFactory {
    /** Keystore alias of the store key; its own key, apart from the pairing key. */
    const val KEY_ALIAS = "gs_devsound_v2"

    /** The alias before, probably in StrongBox: only opened while it exists, never created. */
    private const val OLD_KEY_ALIAS = "gs_devsound_v1"

    fun create(context: Context): DevSoundHook? =
        try {
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
            val store =
                DevSoundStore(
                    File(context.filesDir, "devsound"),
                    storeCipher(),
                    SystemClockSource,
                )
            // adb pull reaches the external files folder; without one the export stays private.
            val exportRoot = context.getExternalFilesDir(null) ?: context.filesDir
            DevSound(
                store = store,
                exporter =
                    DevSoundExport(File(exportRoot, "sound-export"), store, SystemClockSource),
                switches =
                    DataStoreSwitchStore(
                        File(context.filesDir, "datastore/devsound.preferences_pb"),
                        scope,
                    ),
                engineProbe = { SoundEngineLoader.isPresent(context) },
                loadEngine = { SoundEngineLoader.load(context) },
                worker = QueueWorker("gs-sound"),
                clock = SystemClockSource,
                device = DeviceInfo(Build.MODEL, Build.VERSION.RELEASE, appVersion(context)),
                scope = scope,
                player = AudioTrackPlayer(),
            )
        } catch (_: Throwable) {
            null
        }

    /** Without StrongBox: an export decrypts every snippet and would hold up the pairing keys. */
    private fun storeCipher(): RekeyedCipher {
        val old = KeystorePairingCipher(OLD_KEY_ALIAS)
        return RekeyedCipher(
            KeystorePairingCipher(KEY_ALIAS, preferStrongBox = false),
            old,
            oldKeyExists = old::hasKey,
        )
    }

    private fun appVersion(context: Context): String =
        try {
            context.packageManager.getPackageInfo(context.packageName, 0).versionName ?: ""
        } catch (_: Exception) {
            ""
        }
}
