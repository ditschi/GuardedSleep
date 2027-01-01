package org.guardedsleep.app

import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.ParentEffects
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.StreamVolume
import org.guardedsleep.app.media.VolumeMemory
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.EntryPoints
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import uniffi.guardedsleep_core.AlertMode
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.TalkLevel

/** Entry points for notification tests: the classes are only named in intents, never started. */
object FakeEntryPoints : EntryPoints {
    override val mainActivity = android.app.Activity::class.java
    override val lockScreenEntry = android.app.Activity::class.java
    override val alertActivity = android.app.Activity::class.java
    override val alertActionReceiver = android.content.BroadcastReceiver::class.java
}

class FakeClock(var elapsed: Long = 1_000, var wall: Long = 1_700_000_000_000) : Clock {
    override fun elapsedMs() = elapsed

    /** [elapsed] as the typed instant the models take. */
    val now: ElapsedMs
        get() = ElapsedMs(elapsed)

    override fun wallMs() = wall

    fun advance(ms: Long) {
        elapsed += ms
        wall += ms
    }
}

/** Fails [failures] decrypts with [error], then behaves like [FakeCipher]. */
class FlakyCipher(var failures: Int, private val error: () -> Exception) : PairingCipher {
    private val inner = FakeCipher()

    override fun encrypt(plain: ByteArray) = inner.encrypt(plain)

    override fun decrypt(sealed: ByteArray): ByteArray {
        if (failures > 0) {
            failures--
            throw error()
        }
        return inner.decrypt(sealed)
    }

    override fun deleteKey() = inner.deleteKey()
}

/**
 * Holds the first decrypt (or encrypt) after it was armed until [release], like a slow Keystore.
 * The hold is bounded, so a test that never releases it fails instead of hanging.
 */
class GateCipher : PairingCipher {
    private val inner = FakeCipher()
    private val decryptArmed = AtomicBoolean(false)
    private val encryptArmed = AtomicBoolean(false)
    val held = CountDownLatch(1)
    val release = CountDownLatch(1)

    fun armDecrypt() = decryptArmed.set(true)

    fun armEncrypt() = encryptArmed.set(true)

    override fun encrypt(plain: ByteArray): ByteArray {
        holdIf(encryptArmed)
        return inner.encrypt(plain)
    }

    override fun decrypt(sealed: ByteArray): ByteArray {
        holdIf(decryptArmed)
        return inner.decrypt(sealed)
    }

    override fun deleteKey() = inner.deleteKey()

    private fun holdIf(armed: AtomicBoolean) {
        if (!armed.compareAndSet(true, false)) return
        held.countDown()
        check(release.await(10, TimeUnit.SECONDS)) { "the gate was never released" }
    }
}

/** Counts the decrypts: each one is a Keystore call on a phone. */
class CountingCipher : PairingCipher {
    private val inner = FakeCipher()
    val decrypts = AtomicInteger()

    override fun encrypt(plain: ByteArray) = inner.encrypt(plain)

    override fun decrypt(sealed: ByteArray): ByteArray {
        decrypts.incrementAndGet()
        return inner.decrypt(sealed)
    }

    override fun deleteKey() = inner.deleteKey()
}

/** The effects the parent model asked for, in order; the counters below read this one log. */
class RecordingEffects : ParentEffects {
    private sealed interface Effect {
        data class Muted(val muted: Boolean) : Effect

        data object ListenStopped : Effect

        data object TestAlert : Effect

        data class PauseChanged(val untilWallMs: Long?) : Effect

        data class AlertTone(val index: Int) : Effect

        data class AlertGain(val pct: Int) : Effect

        data object AlertEnded : Effect
    }

    private val log = mutableListOf<Effect>()

    /** The alert sequence in order: `tone:<index>` and `gain:<pct>`. */
    val alertPlayed: List<String>
        get() = log.mapNotNull {
            when (it) {
                is Effect.AlertTone -> "tone:${it.index}"
                is Effect.AlertGain -> "gain:${it.pct}"
                Effect.AlertEnded -> "ended"
                else -> null
            }
        }

    val muted: List<Boolean>
        get() = log.filterIsInstance<Effect.Muted>().map { it.muted }

    val listenStopped: Int
        get() = log.count { it == Effect.ListenStopped }

    val tests: Int
        get() = log.count { it == Effect.TestAlert }

    val pauses: List<Long?>
        get() = log.filterIsInstance<Effect.PauseChanged>().map { it.untilWallMs }

    override fun muteRemote(muted: Boolean) {
        log += Effect.Muted(muted)
    }

    override fun listenStopped() {
        log += Effect.ListenStopped
    }

    override fun testAlertArrived(wallMs: Long) {
        log += Effect.TestAlert
    }

    override fun pauseChanged(untilWallMs: Long?) {
        log += Effect.PauseChanged(untilWallMs)
    }

    var softWindowsClosed = 0
        private set

    override fun softWindowClosed() {
        softWindowsClosed++
    }

    override fun alertTone(index: Int) {
        log += Effect.AlertTone(index)
    }

    override fun alertGain(pct: Int) {
        log += Effect.AlertGain(pct)
    }

    override fun alertEnded() {
        log += Effect.AlertEnded
    }
}

/** The outage timestamps of a link status, on the core clock in milliseconds. */
class OutageTimes(
    val lastAlive: Long? = null,
    val downSince: Long? = null,
    val nextLevelAt: Long? = null,
)

fun status(
    state: LinkState,
    level: Int = 0,
    key: String? = null,
    cause: String? = null,
    ack: Long? = null,
    times: OutageTimes = OutageTimes(),
) =
    LinkStatus(
        state,
        level.toUByte(),
        key,
        cause,
        ack?.toULong(),
        times.lastAlive?.toULong(),
        times.downSince?.toULong(),
        times.nextLevelAt?.toULong(),
        AlertMode.TONE,
        false,
    )

class FakeStream(override val max: Int = 15, var value: Int = 3) : StreamVolume {
    override var fixed = false
    var refuse = false
    override var index: Int
        get() = value
        set(v) {
            if (refuse) throw SecurityException("dnd")
            value = v
        }
}

class FakeMemory : VolumeMemory {
    var saved: Pair<Int, Int>? = null

    override fun save(previous: Int, set: Int) {
        saved = previous to set
    }

    override fun load() = saved

    override fun clear() {
        saved = null
    }
}

/** A talk volume over its fake stream and memory, with the two checks every volume test makes. */
class VolumeRig(val stream: FakeStream, val memory: FakeMemory, val volume: AlarmVolume) {
    /** Lowered or raised to [step] on prepare, put back on restore; returns the residual gain. */
    fun assertLoweredAndRestored(level: TalkLevel, startAt: Int, step: Int): Double {
        stream.value = startAt
        val gain = checkNotNull(volume.prepare(level))
        assertEquals(step, stream.value)
        assertEquals(startAt to step, memory.saved)
        volume.restore()
        assertEquals(startAt, stream.value)
        assertNull(memory.saved)
        return gain
    }

    /** The user turns the stream after prepare: restore leaves it alone. */
    fun assertRestoreSkippedWhenUserChanged(level: TalkLevel, startAt: Int, step: Int) {
        stream.value = startAt
        volume.prepare(level)
        assertEquals(step, stream.value)
        stream.value = 9
        volume.restore()
        assertEquals(9, stream.value)
    }
}

/** All slots of both roles in [dir], sealed with the one [cipher]. */
fun pairingsSealedWith(cipher: PairingCipher, dir: java.io.File) =
    RolePairings(
        Role.entries.associateWith { role ->
            (1..RolePairings.capOf(role)).map {
                PairingStore(java.io.File(dir, "p-${role.name.lowercase()}-$it.bin"), cipher)
            }
        }
    )
