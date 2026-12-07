package org.guardedsleep.app.alerts

import android.media.AudioTrack
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.media.AlarmAudioTrack
import org.guardedsleep.app.media.PcmSynth
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlarmTonePlayback
import org.guardedsleep.app.ui.model.AlarmTonePlayback.Preview
import org.guardedsleep.app.ui.model.AlarmTonePlayback.Test
import uniffi.guardedsleep_core.AlarmTone
import uniffi.guardedsleep_core.AlarmToneDemo
import uniffi.guardedsleep_core.AlarmToneDemoKind
import uniffi.guardedsleep_core.ToneSegment
import uniffi.guardedsleep_core.alarmToneDemo

/**
 * One buffer of samples being played. A seam so the JVM tests need no audio device; the real one is
 * [AudioTrackVoices].
 */
interface ToneVoice {
    /**
     * Plays the samples once ([loop] false; [onEnd] runs after the last sample) or until [stop].
     */
    fun start(loop: Boolean, onEnd: () -> Unit)

    /** Stops and frees the voice; safe to call twice. */
    fun stop()
}

fun interface ToneVoiceFactory {
    fun create(samples: ShortArray, rate: Int): ToneVoice?

    /**
     * A voice on the soft output (notification volume, no alarm stream) for the not-connected chain
     * and the connection chime; the default is the alarm voice.
     */
    fun createQuiet(clip: PcmClip): ToneVoice? = create(clip.samples, clip.rate)
}

/** Rendered mono 16-bit samples with their sample rate. */
class PcmClip(val samples: ShortArray, val rate: Int)

/** Plays on the alarm stream, so the user's alarm volume and DND-alarm rules apply. */
object AudioTrackVoices : ToneVoiceFactory {
    override fun create(samples: ShortArray, rate: Int): ToneVoice? =
        loaded(samples.size) {
            AlarmAudioTrack.staticMono(samples.size, rate).also {
                it.write(samples, 0, samples.size)
            }
        }

    override fun createQuiet(clip: PcmClip): ToneVoice? =
        loaded(clip.samples.size) {
            AlarmAudioTrack.quietMono(clip.samples.size, clip.rate).also {
                it.write(clip.samples, 0, clip.samples.size)
            }
        }

    private fun loaded(frames: Int, newTrack: () -> AudioTrack): ToneVoice? =
        runCatching(newTrack).getOrNull()?.let { voice(it, frames) }

    /** [frames] is the written sample count (static mono 16-bit: one frame per sample). */
    private fun voice(track: AudioTrack, frames: Int): ToneVoice {
        return object : ToneVoice {
            private var released = false

            override fun start(loop: Boolean, onEnd: () -> Unit) {
                if (loop) {
                    track.setLoopPoints(0, frames, -1)
                } else {
                    track.setNotificationMarkerPosition(frames - 1)
                    track.setPlaybackPositionUpdateListener(
                        object : AudioTrack.OnPlaybackPositionUpdateListener {
                            override fun onMarkerReached(t: AudioTrack) {
                                onEnd()
                                stop()
                            }

                            override fun onPeriodicNotification(t: AudioTrack) = Unit
                        }
                    )
                }
                track.play()
            }

            @Synchronized
            override fun stop() {
                if (released) return
                released = true
                runCatching { track.stop() }
                track.release()
            }
        }
    }
}

/**
 * Plays the connection alarm tones (recipes from the core, samples from [PcmSynth]). A real alert
 * ([playSoft], [startAlarm]) always stops a preview or test first.
 */
class TonePlayer(
    private val rate: Int = SAMPLE_RATE,
    private val voices: ToneVoiceFactory = AudioTrackVoices,
) {
    private var loop: ToneVoice? = null
    private var loopTone: AlarmTone? = null
    private var loopStartedMs = 0L
    private var pendingTone: AlarmTone? = null
    private val once = mutableListOf<ToneVoice>()
    private var demo: ToneVoice? = null
    private val handler = Handler(Looper.getMainLooper())
    private val switchLoop = Runnable { switchToPending() }
    private val _playback = MutableStateFlow<AlarmTonePlayback>(AlarmTonePlayback.Idle)

    /** What the picker plays right now. */
    val playback: StateFlow<AlarmTonePlayback> = _playback

    @Synchronized
    fun playSoft(tone: AlarmTone) {
        stopDemo()
        playOnce(voices.create(PcmSynth.render(tone.soft, rate), rate))
    }

    /**
     * One tone of the not-connected chain or the connection chime on the soft output, rendered from
     * the core's recipe; it never stops a running alarm.
     */
    @Synchronized
    fun playQuiet(segments: List<ToneSegment>) {
        playOnce(voices.createQuiet(PcmClip(PcmSynth.render(segments, rate), rate)))
    }

    /** Starts [voice] if the output could be created and forgets it when it ends. */
    @Synchronized
    private fun playOnce(voice: ToneVoice?) {
        if (voice == null) return
        once += voice
        voice.start(loop = false) { synchronized(this) { once.remove(voice) } }
    }

    /** The 2000 ms warning tone of the alert sequence; the live audio follows it. */
    @Synchronized
    fun playWarning(tone: AlarmTone) {
        stopDemo()
        val samples = PcmSynth.renderWarning(tone.soft, rate)
        val voice = voices.create(samples, rate) ?: return
        once += voice
        voice.start(loop = false) { synchronized(this) { once.remove(voice) } }
    }

    /**
     * The level-3 alarm: loops until [stop]. A running alarm of another tone switches to [tone] at
     * the start of its next cycle.
     */
    @Synchronized
    fun startAlarm(tone: AlarmTone) {
        stopDemo()
        val running = loopTone
        if (loop == null || running == null) {
            startLoop(tone)
        } else if (running.id == tone.id) {
            handler.removeCallbacks(switchLoop)
            pendingTone = null
        } else {
            pendingTone = tone
            handler.removeCallbacks(switchLoop)
            handler.postDelayed(switchLoop, untilNextCycleMs(running))
        }
    }

    /** Ends a running alarm and any soft tone; a preview or test is left alone ([stopDemo]). */
    @Synchronized
    fun stop() {
        handler.removeCallbacks(switchLoop)
        pendingTone = null
        loop?.stop()
        loop = null
        loopTone = null
        once.forEach { it.stop() }
        once.clear()
    }

    /** Preview: the soft tone, then two alarm cycles, at reduced volume (the core's sequence). */
    @Synchronized
    fun preview(id: AlarmToneId) {
        if (loop != null) return
        startDemo(alarmToneDemo(id.value, AlarmToneDemoKind.PREVIEW), ::Preview)
    }

    /** Test: the soft tone, then the alarm for about 8 seconds, at full volume. */
    @Synchronized
    fun test(id: AlarmToneId) {
        if (loop != null) return
        startDemo(alarmToneDemo(id.value, AlarmToneDemoKind.TEST), ::Test)
    }

    /** Stops a running preview or test at once. */
    @Synchronized
    fun stopDemo() {
        demo?.stop()
        demo = null
        _playback.value = AlarmTonePlayback.Idle
    }

    private fun startLoop(tone: AlarmTone) {
        val voice = voices.create(PcmSynth.render(tone.alarm, rate), rate)
        loopTone = tone
        loopStartedMs = SystemClock.elapsedRealtime()
        loop = voice?.also { it.start(loop = true) {} }
    }

    private fun untilNextCycleMs(tone: AlarmTone): Long {
        val cycle = tone.alarm.sumOf { it.ms.toLong() }.coerceAtLeast(1)
        return cycle - (SystemClock.elapsedRealtime() - loopStartedMs) % cycle
    }

    @Synchronized
    private fun switchToPending() {
        val next = pendingTone ?: return
        pendingTone = null
        loop?.stop()
        loop = null
        startLoop(next)
    }

    private fun startDemo(demo: AlarmToneDemo, state: (AlarmToneId) -> AlarmTonePlayback) {
        stopDemo()
        val samples = PcmSynth.render(demo.segments, rate, demo.gain)
        val voice = voices.create(samples, rate) ?: return
        this.demo = voice
        _playback.value = state(AlarmToneId(demo.id))
        voice.start(loop = false) {
            synchronized(this) {
                if (this.demo === voice) {
                    this.demo = null
                    _playback.value = AlarmTonePlayback.Idle
                }
            }
        }
    }

    companion object {
        const val SAMPLE_RATE = 16_000
    }
}
