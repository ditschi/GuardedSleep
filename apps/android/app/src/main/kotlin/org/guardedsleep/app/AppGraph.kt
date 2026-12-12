package org.guardedsleep.app

import android.Manifest
import android.app.KeyguardManager
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioManager
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import java.io.File
import java.security.SecureRandom
import java.util.concurrent.Executors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.alerts.AlertController
import org.guardedsleep.app.devsound.DevSoundFactory
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.lan.AndroidLan
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.link.SystemClockSource
import org.guardedsleep.app.link.TalkGate
import org.guardedsleep.app.locale.localizedContext
import org.guardedsleep.app.media.AndroidTalkChimePreview
import org.guardedsleep.app.media.AudioRecordAmbientCapture
import org.guardedsleep.app.media.OutputWatcher
import org.guardedsleep.app.media.SpeakerRoute
import org.guardedsleep.app.media.libwebrtc.LibWebRtcMediaEngine
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.outputs.OutputHealth
import org.guardedsleep.app.outputs.OutputHealthReadiness
import org.guardedsleep.app.outputs.OutputSettingsStore
import org.guardedsleep.app.outputs.SmartHomeOutputs
import org.guardedsleep.app.pairing.DefaultPairingMarker
import org.guardedsleep.app.pairing.ForgetMarker
import org.guardedsleep.app.pairing.KeystorePairingCipher
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RemovedMarker
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.SealedTombstoneStore
import org.guardedsleep.app.pairing.TombstoneStore
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.readiness.AndroidDeviceCheckEnv
import org.guardedsleep.app.readiness.AndroidReadinessEnv
import org.guardedsleep.app.readiness.DeviceChecker
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.service.AndroidNetworkWatcher
import org.guardedsleep.app.service.ServiceLauncher
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.settings.SystemDeviceName
import org.guardedsleep.app.signaling.OkHttpSignalingFactory
import org.guardedsleep.app.silence.SilenceController
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.EntryPoints
import org.guardedsleep.app.wiring.PlatformServices

/** Manual dependency graph; one per process, created by [GuardedSleepApp]. */
@OptIn(ExperimentalCoroutinesApi::class)
class AppGraph(context: Context) : PlatformServices {
    private val app = context.applicationContext

    /** `MainActivity` sets it only while resumed with a parent session and the monitor shown. */
    @Volatile var monitorShownOverKeyguard = false

    /** The foreground activity's way to ask the system to unlock; null while none is resumed. */
    @Volatile var unlockRequester: (() -> Unit)? = null

    private val ioScope = CoroutineScope(SupervisorJob() + Dispatchers.IO.limitedParallelism(1))

    // Sealed apart from the pairing: forgetting one must not delete the other.
    val turnStore =
        TurnStore(
            File(app.filesDir, TurnStore.FILE_NAME),
            KeystorePairingCipher(TurnStore.KEY_ALIAS),
        )
    override val settings =
        SettingsRepository(
            PreferenceDataStoreFactory.create(scope = ioScope) {
                File(app.filesDir, "datastore/gs_settings.preferences_pb")
            },
            ioScope,
            turnStore,
        )
    // One sealed file and one Keystore key per saved pairing (slots per role by the cap), so
    // forgetting
    // one never deletes another. Slot 1 keeps the file and key of the one-pairing layout. The
    // legacy single file (pairing.bin) moves into slot 1 of the persisted role on start.
    val pairings =
        RolePairings(
            Role.entries.associateWith {
                val name = it.name.lowercase()
                (1..RolePairings.capOf(it)).map(RolePairings::slotSuffix).map { suffix ->
                    PairingStore(
                        File(app.filesDir, "pairing-$name$suffix.bin"),
                        KeystorePairingCipher(
                            "${KeystorePairingCipher.KEY_ALIAS}_$name${suffix.replace('-', '_')}"
                        ),
                    )
                }
            },
            legacy = PairingStore(File(app.filesDir, "pairing.bin"), KeystorePairingCipher()),
            defaults = DefaultPairingMarker.Files(app.filesDir),
            // No-backup dir: the marker names a pairing and must never be restored on a new phone.
            forgetMarker = ForgetMarker.Files(app.noBackupFilesDir),
            // Sealed and in the no-backup dir like the marker: a tombstone must never be restored
            // on a new phone. One file and one Keystore key per tombstone.
            removedMarker = RemovedMarker.Files(app.noBackupFilesDir),
            tombstones =
                SealedTombstoneStore(
                    (0 until TombstoneStore.CAP).map { n ->
                        PairingStore(
                            File(app.noBackupFilesDir, "tombstone-$n.bin"),
                            KeystorePairingCipher("${KeystorePairingCipher.KEY_ALIAS}_tomb$n"),
                        )
                    }
                ),
        )
    override val entryPoints: EntryPoints = AppEntryPoints
    val silence = SilenceController(app, settings, entryPoints)
    val alerts =
        AlertController(
            app,
            entryPoints,
            toneId = { settings.current.settings.connectionAlarmTone },
            role = { settings.current.role },
            flashEnabled = { settings.current.settings.flashEnabled },
            alertWearables = { settings.current.settings.alertWearables },
            language = { settings.current.settings.language },
        )
    private val outputHealth = OutputHealth()
    val readiness =
        OutputHealthReadiness(
            ReadinessChecker(AndroidReadinessEnv(app), settings, SystemClockSource),
            outputHealth,
        )

    init {
        // The app's alarm players (tone, chime, test alert) read the speaker preference even with
        // no run active, so it follows the setting here and not a link or the media engine.
        SpeakerRoute.install(app.getSystemService(AudioManager::class.java))
        ioScope.launch {
            settings.flow
                .map { it.settings.alertOutput == AlertOutput.SPEAKER_ONLY }
                .distinctUntilChanged()
                .collect(SpeakerRoute::setSpeakerOnly)
        }
        // Notification channel names follow the app language as soon as it changes, not only with
        // the next alert.
        ioScope.launch {
            settings.flow
                .map { it.settings.language }
                .distinctUntilChanged()
                .collect { AlertChannels.ensure(app, it) }
        }
    }

    // Null in alpha and release builds: the release DevSoundFactory holds no collector.
    override val devSound: DevSoundHook? = DevSoundFactory.create(app)

    // The only place a socket or HTTP client is made; it refuses cleartext toward non-private
    // addresses (add-offline-lan task 2.2).
    private val connections = GuardedConnections()

    // The parent's smart home outputs: sealed settings under their own key, both queues off the
    // alert path (add-local-alert-outputs).
    private val smartHome =
        SmartHomeOutputs(
            OutputSettingsStore(
                File(app.filesDir, OutputSettingsStore.FILE_NAME),
                KeystorePairingCipher(OutputSettingsStore.KEY_ALIAS),
            ),
            connections,
            Executors.newSingleThreadScheduledExecutor { r ->
                Thread(r, "gs-outputs").apply { isDaemon = true }
            },
            SystemClockSource,
            outputHealth,
            newInstallId = { ByteArray(INSTALL_ID_BYTES).also(SecureRandom()::nextBytes).toHex() },
        )

    override val controller =
        LinkController(
            settingsRepo = settings,
            pairings = pairings,
            turnStore = turnStore,
            signaling = OkHttpSignalingFactory(connections),
            mediaFactory = { role, ice ->
                LibWebRtcMediaEngine(app, role, ice, devSound?.pcmSink)
            },
            silence = silence,
            alerts = alerts,
            readiness = readiness,
            host = ServiceLauncher(app),
            network = AndroidNetworkWatcher(app),
            // The name the user typed in Settings (empty by default), shown on the other device.
            // Never the phone model (`pairing` "Names are not logged"), never an identifier.
            deviceName = { settings.current.settings.deviceName },
            systemDeviceName = { SystemDeviceName.read(app.contentResolver) },
            defaultNames = { role, n ->
                // The app language at pairing time; the stored name keeps it afterwards.
                val ctx = localizedContext(app, settings.current.settings.language)
                if (role == Role.PARENT) {
                    if (n == 1)
                        ctx.getString(
                            org.guardedsleep.app.contract.R.string
                                .native_ui_connections_default_baby
                        )
                    else
                        ctx.getString(
                            org.guardedsleep.app.contract.R.string
                                .native_ui_connections_default_baby_n,
                            n.toString(),
                        )
                } else {
                    if (n == 1)
                        ctx.getString(
                            org.guardedsleep.app.contract.R.string
                                .native_ui_connections_default_parent
                        )
                    else
                        ctx.getString(
                            org.guardedsleep.app.contract.R.string
                                .native_ui_connections_default_parent_n,
                            n.toString(),
                        )
                }
            },
            talkGate =
                object : TalkGate {
                    override fun micPermission() =
                        app.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
                            PackageManager.PERMISSION_GRANTED

                    // Over the keyguard only the monitor screen may talk (design D6); the alert
                    // screen and every other surface stay blocked on a locked phone.
                    override fun talkAllowed() =
                        monitorShownOverKeyguard ||
                            app.getSystemService(KeyguardManager::class.java)?.isKeyguardLocked !=
                                true
                },
            inviteGate = KeyguardInviteGate(app) { unlockRequester?.invoke() },
            chimePreview = AndroidTalkChimePreview(app),
            deviceChecker = DeviceChecker(AndroidDeviceCheckEnv(app, connections)),
            devSound = devSound,
            ambientCaptures = AudioRecordAmbientCapture.factory(app),
            outputs = smartHome,
            smartHome = smartHome,
            // The baby's offline LAN listener; it binds only while a session is active.
            lan = AndroidLan.listener(app, connections),
        )

    init {
        // The monitor names the audio route and the fallback hint; the system moves the playback.
        OutputWatcher(app.getSystemService(AudioManager::class.java), controller::onOutputChanged)
            .start()
    }
}

private const val INSTALL_ID_BYTES = 8

private fun ByteArray.toHex() = joinToString("") { "%02x".format(it) }

/** The `app` components behind the platform notifications. */
private object AppEntryPoints : EntryPoints {
    override val mainActivity = MainActivity::class.java
    override val lockScreenEntry = LockScreenEntryActivity::class.java
    override val alertActivity = AlertActivity::class.java
    override val alertActionReceiver = AlertActionReceiver::class.java
}

fun Context.graph(): AppGraph = (applicationContext as GuardedSleepApp).graph
