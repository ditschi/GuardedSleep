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

    override fun encrypt(plain: ByteArray) =
        plain.map { (it.toInt() xor 0x5a).toByte() }.toByteArray()

    override fun decrypt(sealed: ByteArray) = encrypt(sealed)

    override fun deleteKey() {
        keyDeleted = true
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
}

/** Everything an [AlertSink] was told, in the order it happened. */
sealed interface SinkEvent {
    data class LinkState(val snapshot: LinkSnapshot) : SinkEvent

    data class LinkLost(val downMs: Long) : SinkEvent

    data class NoiseAlert(
        val kind: NoiseKind,
        val probe: Boolean,
        val snoozed: Boolean,
        val discreet: Boolean,
    ) : SinkEvent

    data object NoiseEnded : SinkEvent

    data object SoundStopped : SinkEvent

    data class NoticeShown(val notice: Notice) : SinkEvent

    data class BackgroundProtection(val lost: Boolean) : SinkEvent

    data object Cleared : SinkEvent
}

/** Records every sink call into one event log; the per-kind views below are read from it. */
class RecordingSink : AlertSink {
    private val log = CopyOnWriteArrayList<SinkEvent>()

    val events: List<SinkEvent>
        get() = log.toList()

    val snapshots: List<LinkSnapshot>
        get() = of<SinkEvent.LinkState>().map { it.snapshot }

    val lost: List<Long>
        get() = of<SinkEvent.LinkLost>().map { it.downMs }

    /** (kind, probe, snoozed) of each noise alert. */
    val noise: List<Triple<NoiseKind, Boolean, Boolean>>
        get() = of<SinkEvent.NoiseAlert>().map { Triple(it.kind, it.probe, it.snoozed) }

    /** Real (non-probe) alerts that opened a new event: full-screen, audio, repeating vibration. */
    val fullNoiseAlerts: Int
        get() = of<SinkEvent.NoiseAlert>().count { it.kind == NoiseKind.NEW && !it.probe }

    val noiseDiscreet: List<Boolean>
        get() = of<SinkEvent.NoiseAlert>().map { it.discreet }

    val notices: List<Notice>
        get() = of<SinkEvent.NoticeShown>().map { it.notice }

    val fgsLost: List<Boolean>
        get() = of<SinkEvent.BackgroundProtection>().map { it.lost }

    val ended: Int
        get() = count(SinkEvent.NoiseEnded)

    val soundStopped: Int
        get() = count(SinkEvent.SoundStopped)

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

    override fun noiseAlert(kind: NoiseKind, probe: Boolean, snoozed: Boolean, discreet: Boolean) {
        log += SinkEvent.NoiseAlert(kind, probe, snoozed, discreet)
    }

    override fun noiseEnded() {
        log += SinkEvent.NoiseEnded
    }

    override fun stopNoiseSound() {
        log += SinkEvent.SoundStopped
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
