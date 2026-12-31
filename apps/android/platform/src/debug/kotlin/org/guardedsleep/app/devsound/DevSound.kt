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
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewState

/**
 * The dev-only sound collector (`spike-sound-classification`): a pure observer of the baby device's
 * audio and noise gate that stores one report entry (and optionally one snippet) per loud period
 * and never changes an alert.
 *
 * Threads: [pcmSink] runs on the audio thread (copy only: no allocation, lock or I/O), the level
 * and gate calls on the core thread (short, under one lock), scoring and storing on [worker]. The
 * gate rule is the Rust collector's: this class only cuts audio for the periods it reports.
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
    private val player: PcmPlayer,
) : DevSoundHook, DevSettings {
    /** Capture-rate samples; the audio thread is the only writer of [written]. */
    private class Ring {
        val data = ShortArray(CAPACITY)

        @Volatile var written = 0L

        @Volatile var rate = 0
    }

    /** What was in effect when a period finished; it goes into the entry. */
    private class Capture(
        val gate: GateParams,
        val keepAudio: Boolean,
        val noiseEventSent: Boolean,
    )

    private class Snap(val pcm: ShortArray, val len: Int)

    /**
     * Where a period sits in the ring (absolute sample counters); the copy happens on the worker.
     */
    private class Cut(val ring: Ring, val startPos: Long, val endPos: Long, val rate: Int)

    private val gateLock = Any()
    private val jobs = ConcurrentLinkedQueue<Job>()
    private val dropped = AtomicInteger()

    @Volatile private var engine: SoundEngine? = null
    @Volatile private var ring: Ring? = null
    @Volatile private var classify = false
    @Volatile private var keepAudio = false
    /** True from the start of a baby run to its stop: playback is refused meanwhile. */
    @Volatile private var monitoring = false
    @Volatile private var reviewOpen = false
    private val reviewLock = Any()
    /** The records the open review shows; guarded by [reviewLock]. */
    private var reviewed = emptyList<ReviewRecord>()
    /** When the core sent a noise event, recent ones only; guarded by [gateLock]. */
    private val noticeTimes = ArrayDeque<ElapsedMs>()
    @Volatile private var exportedAtMs: Long? = null

    // Core thread only, under gateLock.
    private var gate = GateParams(threshold = 0.1, holdMs = 5_000L)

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
    private val _review = MutableStateFlow(ReviewState())
    override val review: StateFlow<ReviewState> = _review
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

    override fun setKeepAwake(on: Boolean) {
        _state.value = _state.value.copy(keepAwake = on)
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
            reloadReview()
        }
    }

    // ---- review (`sound-label-review`) -------------------------------------------------------

    override fun reviewOpen() {
        reviewOpen = true
        _review.value = ReviewState(loading = true, playBlocked = monitoring)
        launchTracked { reloadReview() }
    }

    override fun reviewClose() {
        reviewOpen = false
        stopPlayback()
        // Without the lock: the UI thread must not wait for a reload that is decrypting entries.
        _review.value = ReviewState()
    }

    override fun label(base: String, label: ReviewLabel) {
        launchTracked {
            if (!store.setLabel(base, label)) return@launchTracked reloadReview()
            // Patched in memory: reading every sealed entry again would delay each tap.
            showReview { all -> all.map { if (it.base == base) it.copy(label = label) else it } }
        }
    }

    /**
     * The block is checked here, in the debug implementation, and again right before the player
     * starts: the screen's disabled button is not the guard. Nothing is decrypted before it passes.
     */
    override fun play(base: String) {
        if (monitoring) return
        launchTracked {
            val wav = store.wav(base) ?: return@launchTracked
            val pcm = Wav.decode(wav)
            if (monitoring) return@launchTracked
            _review.value = _review.value.copy(playing = base)
            val started = player.play(pcm, Wav.RATE) { onPlayed(base) }
            if (!started) _review.value = _review.value.copy(playing = null)
        }
    }

    override fun stopPlayback() {
        try {
            player.stop()
        } catch (_: Throwable) {
            // A player that fails to stop must not reach the monitoring thread.
        }
        if (_review.value.playing != null) _review.value = _review.value.copy(playing = null)
    }

    private fun onPlayed(base: String) {
        if (_review.value.playing == base) _review.value = _review.value.copy(playing = null)
    }

    /** Reads the stored entries again; the review shows every recording. */
    private fun reloadReview() {
        if (reviewOpen) showReview { reviewRecords(store.entries()) }
    }

    /** Publishes the review after [change] to its records; nothing while the screen is closed. */
    private fun showReview(change: (List<ReviewRecord>) -> List<ReviewRecord>) {
        synchronized(reviewLock) {
            if (!reviewOpen) return
            reviewed = change(reviewed)
            val stats = reviewStats(reviewed)
            val items = reviewItems(reviewed)
            _review.update {
                ReviewState(stats, items, playing = it.playing, playBlocked = monitoring)
            }
            // Closed while this ran: the closed screen's state is empty.
            if (!reviewOpen) _review.value = ReviewState()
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
            e.setParams(gate)
            engine = e
            ring = Ring()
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
            if (channels < 1 || rate !in 1..MAX_RATE) return
            // Written before `written` (volatile), so a reader of `written` sees this rate or a
            // newer one.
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

    override fun onNoiseSettings(gate: GateParams) {
        synchronized(gateLock) {
            this.gate = gate
            guarded { engine?.setParams(gate) }
        }
    }

    override fun onNoiseEventSent(at: ElapsedMs) {
        synchronized(gateLock) {
            noticeTimes.addLast(at)
            // A period is at most 30 s and is closed within seconds; older notices cannot matter.
            while (at - noticeTimes.first() > NOTICE_KEEP_MS) noticeTimes.removeFirst()
        }
    }

    override fun onNoisePaused(paused: Boolean, at: ElapsedMs) {
        synchronized(gateLock) { guarded { engine?.pause(paused, at) } }
    }

    override fun onMicLevel(rms: Double, at: ElapsedMs) {
        if (!classify || !active) return
        synchronized(gateLock) {
            val e = engine ?: return
            guarded { e.sample(at, rms)?.let { finishPeriod(e, it, at) } }
        }
    }

    private inline fun guarded(block: () -> Unit) {
        try {
            block()
        } catch (_: Throwable) {
            fail()
        }
    }

    /** [at] is the sample that finished [p]; scoring and storing happen on the worker. */
    private fun finishPeriod(e: SoundEngine, p: SoundPeriod, at: ElapsedMs) {
        val capture =
            Capture(
                gate = gate,
                keepAudio = keepAudio,
                // D48: sent iff the core's notice fell inside the period (caller holds gateLock).
                noiseEventSent = noticeTimes.any { it >= p.stretchStart && it <= p.end },
            )
        val cut = cutOf(p, at)
        val segmentIndex = p.segmentIndex
        val startWall = clock.wallMs() - (at - p.stretchStart)
        submit {
            if (engine !== e) return@submit
            // A period the ring has overwritten is dropped, not trimmed: a partial cut would be
            // scored as if whole.
            val snap = snapshot(e, cut)
            if (snap == null) {
                dropped.incrementAndGet()
                return@submit
            }
            // The scorer refuses under 0.5 s and a follow-on segment can be that short (D51): the
            // scoring input is zero-padded to the minimum, the stored snippet stays as it was cut.
            val scoreLen = maxOf(snap.len, MIN_SCORE_SAMPLES)
            val result = e.score(snap.pcm.copyOf(scoreLen), scoreLen)
            val entry =
                ReportEntry(
                    startMs = startWall,
                    durationMs = p.end - p.stretchStart,
                    peakLevel = p.peakRms,
                    noiseThreshold = capture.gate.threshold,
                    holdMs = capture.gate.holdMs,
                    noiseEventSent = capture.noiseEventSent,
                    segmentIndex = segmentIndex,
                    modelId = result.modelId,
                    modelVersion = result.modelVersion,
                    result = result,
                    device = device,
                )
            store.write(
                entry.toJson(),
                if (capture.keepAudio) Wav.encode(snap.pcm, snap.len) else null,
            )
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

    /** Positions only, taken under the gate lock: no allocation on the core thread. */
    private fun cutOf(p: SoundPeriod, at: ElapsedMs): Cut? {
        val r = ring ?: return null
        val w = r.written
        val rate = r.rate
        if (rate !in 1..MAX_RATE) return null
        val startPos = w - (at - p.start) * rate / 1000
        val endPos = minOf(w, w - (at - p.end) * rate / 1000)
        return Cut(r, maxOf(0L, startPos), endPos, rate)
    }

    /** The audio of [cut] as mono 32 kHz, or null when the ring has overwritten any of it. */
    private fun snapshot(e: SoundEngine, cut: Cut?): Snap? {
        if (cut == null) return Snap(ShortArray(0), 0)
        val r = cut.ring
        val cap = r.data.size
        val n = maxOf(0L, cut.endPos - cut.startPos).toInt()
        val raw = ShortArray(n)
        for (i in 0 until n) raw[i] = r.data[((cut.startPos + i) % cap).toInt()]
        // Read after the copy: the writer may have lapped the start while it ran.
        if (r.written - cut.startPos > cap) return null
        // D47: the core's resampler filters before it drops samples; no aliasing.
        val out = if (cut.rate == Wav.RATE) raw else e.toSnippetRate(raw, cut.rate)
        return Snap(out, out.size)
    }

    // ---- housekeeping ------------------------------------------------------------------------

    override fun onMonitoringStart() {
        monitoring = true
        stopPlayback()
        launchTracked { reloadReview() }
        sweep()
    }

    override fun onMonitoringStop() {
        monitoring = false
        launchTracked { reloadReview() }
    }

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
                keepAwake = _state.value.keepAwake,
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
        stopPlayback()
        worker.close()
        closeEngine(engine)
    }

    private companion object {
        const val MAX_RATE = 48_000

        /** The Rust scorer refuses less than 0.5 s of 32 kHz audio. */
        const val MIN_SCORE_SAMPLES = 16_000

        /** How long a notice time is kept, well beyond a 30 s period plus its closing delay. */
        const val NOTICE_KEEP_MS = 120_000L

        /** Longest hold (15 s) + 2 s lead + 30 s snippet + 3 s slack, at the highest rate. */
        const val CAPACITY = MAX_RATE * 50
    }
}
