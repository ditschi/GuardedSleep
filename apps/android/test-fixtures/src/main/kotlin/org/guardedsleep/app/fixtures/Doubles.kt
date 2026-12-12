package org.guardedsleep.app.fixtures

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.time.Duration
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.settings.SettingsRepository

/** Settings on a DataStore file in [dir]; writes complete on the caller's thread. */
fun testSettings(
    dir: File,
    name: String = "s",
    scope: CoroutineScope = CoroutineScope(Dispatchers.Unconfined),
): SettingsRepository {
    return SettingsRepository(
        PreferenceDataStoreFactory.create(scope = scope) { File(dir, "$name.preferences_pb") },
        scope,
    )
}

/** Reversible, not secure: only for tests of the file handling. */
class FakeCipher : PairingCipher {
    var keyDeleted = false

    /** The Keystore is busy: reading fails with a passing condition, not a lost key. */
    @Volatile var unreadable = false

    override fun encrypt(plain: ByteArray) =
        plain.map { (it.toInt() xor 0x5a).toByte() }.toByteArray()

    override fun decrypt(sealed: ByteArray): ByteArray {
        check(!unreadable) { "keystore busy" }
        return encrypt(sealed)
    }

    override fun deleteKey(): Boolean {
        keyDeleted = true
        return true
    }
}

/**
 * As [FakeCipher], but its writes fail on demand. Only a failed write that carries the connected
 * flag (`"cs":true`) is recorded: other writes (mailbox set, names) are not tries of that write.
 */
class FlakyCipher(private val nowMs: () -> Long) : PairingCipher {
    private val inner = FakeCipher()
    @Volatile var failing = false
    val failedAtMs = java.util.concurrent.CopyOnWriteArrayList<Long>()

    override fun encrypt(plain: ByteArray): ByteArray {
        if (failing) {
            if (String(plain, Charsets.UTF_8).contains("\"cs\":true")) failedAtMs += nowMs()
            error("sealed write failed")
        }
        return inner.encrypt(plain)
    }

    override fun decrypt(sealed: ByteArray) = inner.decrypt(sealed)

    override fun deleteKey() = inner.deleteKey()

    val keyDeleted: Boolean
        get() = inner.keyDeleted
}

/** Everything an [AlertSink] was told, in the order it happened. */
sealed interface SinkEvent {
    data class LinkState(val snapshot: LinkSnapshot) : SinkEvent

    data class LinkLost(val downMs: Long) : SinkEvent

    data class NoiseAlert(
        val kind: NoiseKind,
        val probe: Boolean,
    ) : SinkEvent

    data object NoiseEnded : SinkEvent

    data object NotificationRealert : SinkEvent

    data object Vibrated : SinkEvent

    data object Pulsed : SinkEvent

    data class ClaimedElsewhere(val active: Boolean) : SinkEvent

    data class ClaimOffer(val offered: Boolean) : SinkEvent

    data object WarningTone : SinkEvent

    data class NoticeShown(val notice: Notice) : SinkEvent

    data class BackgroundProtection(val lost: Boolean) : SinkEvent

    data object Cleared : SinkEvent

    /** A chain tone at [atMs] (elapsed clock); only the urgent one vibrates (AlertController). */
    data class ChainTone(val atMs: Long, val urgent: Boolean) : SinkEvent

    data class ChainPrompt(val atMs: Long) : SinkEvent

    data class ConnectedChime(val atMs: Long) : SinkEvent

    data class NotConnectedNotification(val shown: Boolean) : SinkEvent

    data class PlacesFullNotification(val shown: Boolean) : SinkEvent

    data class RemovedNotification(val shown: Boolean) : SinkEvent

    data class RemovalNoticeNotification(val shown: Boolean) : SinkEvent
}

/** Records every sink call into one event log; the per-kind views below are read from it. */
class RecordingSink(private val nowMs: () -> Long = { 0L }) : AlertSink {
    private val log = CopyOnWriteArrayList<SinkEvent>()

    /** Fake of the notification bridge to a watch; false while the watch is out of range. */
    @Volatile var watchBridgeAvailable: Boolean = true

    val events: List<SinkEvent>
        get() = log.toList()

    val snapshots: List<LinkSnapshot>
        get() = of<SinkEvent.LinkState>().map { it.snapshot }

    val lost: List<Long>
        get() = of<SinkEvent.LinkLost>().map { it.downMs }

    /** (kind, probe) of each noise alert. */
    val noise: List<Pair<NoiseKind, Boolean>>
        get() = of<SinkEvent.NoiseAlert>().map { Pair(it.kind, it.probe) }

    /** Real (non-probe) alerts that opened a new event: full-screen, audio, repeating vibration. */
    val fullNoiseAlerts: Int
        get() = of<SinkEvent.NoiseAlert>().count { it.kind == NoiseKind.NEW && !it.probe }

    val notices: List<Notice>
        get() = of<SinkEvent.NoticeShown>().map { it.notice }

    val fgsLost: List<Boolean>
        get() = of<SinkEvent.BackgroundProtection>().map { it.lost }

    val chainTones: List<SinkEvent.ChainTone>
        get() = of<SinkEvent.ChainTone>()

    val prompts: List<SinkEvent.ChainPrompt>
        get() = of<SinkEvent.ChainPrompt>()

    val chimes: List<SinkEvent.ConnectedChime>
        get() = of<SinkEvent.ConnectedChime>()

    /** The persistent notification is up: shown last, not hidden or cleared since. */
    val notConnectedNotificationShown: Boolean
        get() =
            when (
                val last = log.lastOrNull {
                    it is SinkEvent.NotConnectedNotification || it == SinkEvent.Cleared
                }
            ) {
                is SinkEvent.NotConnectedNotification -> last.shown
                else -> false
            }

    /** The "places full" notification is up: shown last, not hidden or cleared since. */
    val placesFullNotificationShown: Boolean
        get() =
            when (
                val last = log.lastOrNull {
                    it is SinkEvent.PlacesFullNotification || it == SinkEvent.Cleared
                }
            ) {
                is SinkEvent.PlacesFullNotification -> last.shown
                else -> false
            }

    /** How many times the notification was told to re-alert. */
    val notificationRealerts: Int
        get() = count(SinkEvent.NotificationRealert)

    val ended: Int
        get() = count(SinkEvent.NoiseEnded)

    /** Each silence (`true`) and resume (`false`) the other parent's claim caused. */
    val claimSilences: List<Boolean>
        get() = of<SinkEvent.ClaimedElsewhere>().map { it.active }

    /** Each time the notification's claim action was offered (`true`) or withdrawn (`false`). */
    val claimOffers: List<Boolean>
        get() = of<SinkEvent.ClaimOffer>().map { it.offered }

    val vibrations: Int
        get() = count(SinkEvent.Vibrated)

    /** Times the alert was stopped (a pause, a reaction or the end of the noise). */
    val noiseEnds: Int
        get() = count(SinkEvent.NoiseEnded)

    val pulses: Int
        get() = count(SinkEvent.Pulsed)

    /** Times the core's warning tone of the alert sequence was due. */
    val warningTones: Int
        get() = count(SinkEvent.WarningTone)

    val cleared: Int
        get() = count(SinkEvent.Cleared)

    private inline fun <reified E : SinkEvent> of(): List<E> = log.filterIsInstance<E>()

    private fun count(event: SinkEvent) = log.count { it == event }

    override fun linkState(snapshot: LinkSnapshot) {
        log += SinkEvent.LinkState(snapshot)
    }

    override fun linkLost(downMs: Long) {
        log += SinkEvent.LinkLost(downMs)
    }

    override fun noiseAlert(kind: NoiseKind, probe: Boolean) {
        log += SinkEvent.NoiseAlert(kind, probe)
    }

    override fun vibrate() {
        log += SinkEvent.Vibrated
    }

    override fun pulseOnce() {
        log += SinkEvent.Pulsed
    }

    override fun claimOffered(offered: Boolean) {
        log += SinkEvent.ClaimOffer(offered)
    }

    override fun claimedElsewhere(active: Boolean) {
        log += SinkEvent.ClaimedElsewhere(active)
    }

    override fun notificationRealert() {
        log += SinkEvent.NotificationRealert
    }

    override fun warningTone() {
        log += SinkEvent.WarningTone
    }

    override fun noiseEnded() {
        log += SinkEvent.NoiseEnded
    }

    override fun notice(notice: Notice) {
        log += SinkEvent.NoticeShown(notice)
    }

    override fun backgroundProtection(lost: Boolean) {
        log += SinkEvent.BackgroundProtection(lost)
    }

    override fun clear() {
        log += SinkEvent.Cleared
    }

    override fun chainTone(urgent: Boolean) {
        log += SinkEvent.ChainTone(nowMs(), urgent)
    }

    override fun chainPrompt() {
        log += SinkEvent.ChainPrompt(nowMs())
    }

    override fun connectedChime() {
        log += SinkEvent.ConnectedChime(nowMs())
    }

    override fun notConnectedNotification(shown: Boolean) {
        log += SinkEvent.NotConnectedNotification(shown)
    }

    override fun placesFullNotification(shown: Boolean) {
        log += SinkEvent.PlacesFullNotification(shown)
    }

    override fun removedNotification(shown: Boolean) {
        log += SinkEvent.RemovedNotification(shown)
    }

    override fun removalNoticeNotification(shown: Boolean) {
        log += SinkEvent.RemovalNoticeNotification(shown)
    }
}

/** A healthy, charging phone whose microphone hears a quiet room; a journey changes one fact. */
class FakeDeviceCheckEnv : org.guardedsleep.app.readiness.DeviceCheckEnv {
    @Volatile var reachable = true
    @Volatile var micRms: Double? = 0.002
    val probed = java.util.concurrent.CopyOnWriteArrayList<String>()

    override fun micGranted() = true

    override fun battery() =
        org.guardedsleep.app.readiness.BatterySnapshot(80, charging = true, unhealthy = false)

    override fun batteryOptimizationIgnored() = true

    override fun dndAccessGranted() = true

    override fun sampleMicRms(duration: Duration, cancelled: () -> Boolean): Double? = micRms

    override fun probeMailbox(url: String, timeout: Duration): Boolean {
        probed += url
        return reachable
    }
}

/**
 * Runs every task at once on the calling thread. The device checker blocks on its probes, which a
 * virtual scheduler cannot serve, so its pool is this one.
 */
class InlineExecutorService : java.util.concurrent.AbstractExecutorService() {
    @Volatile private var down = false

    override fun execute(command: Runnable) = command.run()

    override fun shutdown() {
        down = true
    }

    override fun shutdownNow(): MutableList<Runnable> {
        down = true
        return mutableListOf()
    }

    override fun isShutdown() = down

    override fun isTerminated() = down

    override fun awaitTermination(timeout: Long, unit: java.util.concurrent.TimeUnit) = down
}
