package org.guardedsleep.app.devsound

import android.content.Context
import java.nio.ByteBuffer
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState

/**
 * The dev-only sound collector (`spike-sound-classification`): a pure observer of the baby device's
 * audio and noise gate that stores one report entry (and optionally one snippet) per loud period
 * and never changes an alert.
 *
 * Threads: [pcmSink] runs on the audio thread (copy only: no allocation, lock or I/O), the level
 * and gate calls on the core thread (short, under one lock), scoring and storing on [worker].
 * Whatever throws disables the collector for the rest of the run (D12).
 */
class DevSound(
    private val store: DevSoundStore,
    private val exporter: DevSoundExport,
    private val switches: SwitchStore,
    private val engineProbe: () -> Boolean,
    private val loadEngine: () -> SoundEngine?,
    private val worker: Worker,
    private val clock: Clock,
    private val device: DeviceInfo,
    private val scope: CoroutineScope,
) : DevSoundHook, DevSettings {
    /** Capture-rate samples; the audio thread is the only writer of [written]. */
    private class Ring {
        val data = ShortArray(CAPACITY)

        @Volatile var written = 0L

        @Volatile var rate = 0
    }

    private class Period(
        val stretchStartMs: Long,
        val snippetStartMs: Long,
        var peak: Double,
        val noiseEventSent: Boolean,
        val keepAudio: Boolean,
        val threshold: Double,
        val holdMs: Long,
    ) {
        var capSnap: Snap? = null
        @Volatile var result: SoundResult? = null
    }

    private class Snap(val pcm: ShortArray, val len: Int)

    private val gateLock = Any()
    private val jobs = ConcurrentLinkedQueue<Job>()
    private val dropped = AtomicInteger()

    @Volatile private var engine: SoundEngine? = null
    @Volatile private var ring: Ring? = null
    @Volatile private var classify = false
    @Volatile private var keepAudio = false
    @Volatile private var linkVerified = false
    @Volatile private var exportedAtMs: Long? = null

    // Core thread only, under gateLock.
    private var threshold = 0.1
    private var holdMs = 5_000L
    private var paused = false
    private var period: Period? = null

    /** False once anything failed: the collector then ignores every call. */
    @Volatile
    var active = true
        private set

    val ringAllocated: Boolean
        get() = ring != null

    val droppedPeriods: Int
        get() = dropped.get()

    private var entryCount = 0
    private var snippetCount = 0
    private val _state = MutableStateFlow(DevSettingsState(engineAvailable = engineProbe()))
    private val _reminder = MutableStateFlow(false)

    override val state: StateFlow<DevSettingsState> = _state
    override val reminder: StateFlow<Boolean> = _reminder
    override val settings: DevSettings
        get() = this

    override val pcmSink = PcmSink { pcm, channels, rate -> onPcm(pcm, channels, rate) }

    init {
        launchTracked {
            val saved = switches.load()
            exportedAtMs = saved.exportedAtMs
            if (saved.classify && enableClassify()) keepAudio = saved.keepAudio
            publish()
            sweepNow()
        }
    }

    // ---- settings ----------------------------------------------------------------------------

    override fun setClassify(on: Boolean) {
        launchTracked {
            if (on) enableClassify() else disableClassify()
            publish()
            persist()
        }
    }

    override fun setKeepAudio(on: Boolean) {
        launchTracked {
            // Audio is only kept together with the classifier (D10).
            keepAudio = on && classify
            publish()
            persist()
        }
    }

    override fun export() {
        launchTracked {
            exportedAtMs = exporter.export()
            publish()
            persist()
        }
    }

    override fun deleteAll() {
        launchTracked {
            store.deleteAll()
            exporter.delete()
            exportedAtMs = null
            refreshCounts()
            persist()
        }
    }

    private fun enableClassify(): Boolean {
        if (classify || !active) return classify
        val e = if (engineProbe()) runCatching { loadEngine() }.getOrNull() else null
        if (e == null) {
            _state.value = _state.value.copy(engineAvailable = false)
            return false
        }
        synchronized(gateLock) {
            e.gateSetParams(threshold, holdMs)
            engine = e
            ring = Ring()
            period = null
            classify = true
        }
        return true
    }

    private fun disableClassify() {
        val e: SoundEngine?
        synchronized(gateLock) {
            e = engine
            classify = false
            keepAudio = false
            engine = null
            ring = null
            period = null
        }
        closeEngine(e)
    }

    private fun closeEngine(e: SoundEngine?) {
        if (e != null && !worker.submit { e.close() }) e.close()
    }

    private fun fail() {
        active = false
        disableClassify()
        publish()
    }

    // ---- audio thread ------------------------------------------------------------------------

    private fun onPcm(pcm: ByteBuffer, channels: Int, rate: Int) {
        try {
            val r = ring ?: return
            if (channels < 1 || rate > MAX_RATE) return
            r.rate = rate
            val cap = r.data.size
            var w = r.written
            var idx = (w % cap).toInt()
            var i = pcm.position()
            val frameBytes = channels * 2
            val limit = pcm.limit()
            // Absolute gets on the shared buffer: no duplicate, no change of its byte order.
            while (i + frameBytes <= limit) {
                var sum = 0
                repeat(channels) {
                    sum += (pcm.get(i).toInt() and 0xff) or (pcm.get(i + 1).toInt() shl 8)
                    i += 2
                }
                r.data[idx] = (sum / channels).toShort()
                if (++idx == cap) idx = 0
                w++
            }
            r.written = w
        } catch (t: Throwable) {
            active = false
            ring = null
            throw t
        }
    }

    // ---- core thread -------------------------------------------------------------------------

    override fun onNoiseSettings(threshold: Double, holdMs: Long) {
        synchronized(gateLock) {
            this.threshold = threshold
            this.holdMs = holdMs
            engine?.gateSetParams(threshold, holdMs)
        }
    }

    override fun onLinkVerified(verified: Boolean) {
        linkVerified = verified
    }

    override fun onNoisePaused(paused: Boolean, nowMs: Long) {
        synchronized(gateLock) {
            if (this.paused == paused) return
            this.paused = paused
            // A period cut by a pause is dropped; the hold starts over when detection resumes.
            if (paused) period = null else guarded { engine?.gateRestartHold(nowMs) }
        }
    }

    override fun onMicLevel(rms: Double, nowMs: Long) {
        if (!classify || !active) return
        synchronized(gateLock) {
            val e = engine ?: return
            if (paused) return
            guarded {
                period?.let { it.peak = maxOf(it.peak, rms) }
                when (val edge = e.gateSample(nowMs, rms)) {
                    is GateEdge.Loud -> open(edge, nowMs)
                    GateEdge.Quiet -> finishPeriod(e, nowMs)
                    GateEdge.None -> Unit
                }
                capIfDue(e, nowMs)
            }
        }
    }

    private inline fun guarded(block: () -> Unit) {
        try {
            block()
        } catch (_: Throwable) {
            fail()
        }
    }

    private fun open(edge: GateEdge.Loud, nowMs: Long) {
        period =
            Period(
                stretchStartMs = edge.stretchStartMs,
                snippetStartMs = edge.stretchStartMs - LEAD_MS,
                peak = edge.rms,
                noiseEventSent = linkVerified,
                keepAudio = keepAudio,
                threshold = threshold,
                holdMs = holdMs,
            )
        capIfDue(engine ?: return, nowMs)
    }

    /** At the 30 s cap the first 30 s are scored at once; the entry still waits for Quiet (D13). */
    private fun capIfDue(e: SoundEngine, nowMs: Long) {
        val p = period ?: return
        if (p.capSnap != null || nowMs < p.snippetStartMs + SNIPPET_MAX_MS) return
        val snap = snapshot(p.snippetStartMs, p.snippetStartMs + SNIPPET_MAX_MS, nowMs)
        p.capSnap = snap
        submit {
            if (engine === e) p.result = e.score(snap.pcm, snap.len)
        }
    }

    private fun finishPeriod(e: SoundEngine, nowMs: Long) {
        val p = period ?: return
        period = null
        val snap = p.capSnap ?: snapshot(p.snippetStartMs, nowMs, nowMs)
        val startWall = clock.wallMs() - (nowMs - p.stretchStartMs)
        submit {
            if (engine !== e) return@submit
            val result = p.result ?: e.score(snap.pcm, snap.len)
            val entry =
                ReportEntry(
                    startMs = startWall,
                    durationMs = nowMs - p.stretchStartMs,
                    peakLevel = p.peak,
                    noiseThreshold = p.threshold,
                    holdMs = p.holdMs,
                    noiseEventSent = p.noiseEventSent,
                    modelId = e.modelId,
                    modelVersion = e.modelVersion,
                    result = result,
                    device = device,
                )
            store.write(entry.toJson(), if (p.keepAudio) Wav.encode(snap.pcm, snap.len) else null)
            store.sweep()
            refreshCounts()
        }
    }

    /** Runs [job] on the worker; a full queue drops it, any failure ends the collection. */
    private fun submit(job: () -> Unit) {
        val accepted = worker.submit {
            try {
                job()
            } catch (_: Throwable) {
                fail()
            }
        }
        if (!accepted) dropped.incrementAndGet()
    }

    /** The audio of [fromMs, toMs] as mono 32 kHz, cut from the ring as of [nowMs]. */
    private fun snapshot(fromMs: Long, toMs: Long, nowMs: Long): Snap {
        val r = ring ?: return Snap(ShortArray(0), 0)
        val rate = r.rate
        if (rate <= 0) return Snap(ShortArray(0), 0)
        val w = r.written
        val cap = r.data.size
        val oldest = maxOf(0L, w - cap)
        val startPos = maxOf(oldest, w - (nowMs - fromMs) * rate / 1000)
        val endPos = minOf(w, w - (nowMs - toMs) * rate / 1000)
        val n = maxOf(0L, endPos - startPos)
        val m = (n * Wav.RATE / rate).toInt()
        val out = ShortArray(m)
        for (i in 0 until m) out[i] =
            r.data[((startPos + i.toLong() * rate / Wav.RATE) % cap).toInt()]
        return Snap(out, m)
    }

    // ---- housekeeping ------------------------------------------------------------------------

    override fun onMonitoringStart() = sweep()

    override fun sweep() {
        launchTracked { sweepNow() }
    }

    private suspend fun sweepNow() {
        store.sweep()
        if (exporter.expireIfDue(exportedAtMs)) exportedAtMs = null
        if (!exporter.exists() && exportedAtMs != null) exportedAtMs = null
        refreshCounts()
        persist()
    }

    private fun refreshCounts() {
        val c = store.counts()
        entryCount = c.entries
        snippetCount = c.snippets
        publish()
    }

    private fun publish() {
        _state.value =
            DevSettingsState(
                classify = classify,
                keepAudio = keepAudio,
                engineAvailable = _state.value.engineAvailable,
                entryCount = entryCount,
                snippetCount = snippetCount,
                exported = exporter.exists(),
            )
        _reminder.value = classify || keepAudio
    }

    private suspend fun persist() {
        switches.save(PersistedSwitches(classify, keepAudio, exportedAtMs))
    }

    override fun reminderLine(context: Context): String? =
        if (_reminder.value) context.getString(R.string.native_dev_notif_line) else null

    private fun launchTracked(block: suspend () -> Unit) {
        val job = scope.launch {
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                // A failing disk or store must not take the app down; the next call retries.
            }
        }
        jobs.add(job)
        jobs.removeAll { it.isCompleted }
    }

    /** Tests: waits for every started settings or housekeeping job. */
    suspend fun awaitSettled() {
        while (true) (jobs.poll() ?: return).join()
    }

    fun close() {
        worker.close()
        closeEngine(engine)
    }

    private companion object {
        const val MAX_RATE = 48_000

        /** Longest hold (15 s) + 2 s lead + 30 s snippet + 3 s slack, at the highest rate. */
        const val CAPACITY = MAX_RATE * 50
        const val LEAD_MS = 2_000L
        const val SNIPPET_MAX_MS = 30_000L
    }
}
