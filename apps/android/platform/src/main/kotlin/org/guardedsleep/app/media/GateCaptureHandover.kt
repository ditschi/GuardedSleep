package org.guardedsleep.app.media

/** The own microphone reader of the noise gate; [start] returns null, or why it could not start. */
interface GateRecorder {
    fun start(): String?

    fun stop()
}

/**
 * Decides which microphone reader feeds the noise gate: libwebrtc's audio device module records
 * only while an audio send stream is active, so a quiet (detached) baby would deliver no level and
 * no noise alert (`quiet-link-no-rtp` design §0). The own [GateRecorder] therefore runs exactly
 * while the module does not, never both (Android shares the microphone only for some sources). The
 * module's callbacks come on its own threads; every transition is serialised here and idempotent.
 */
class GateCaptureHandover(
    private val recorder: GateRecorder,
    private val report: (String) -> Unit,
) {
    private var admRunning = false
    private var ownRunning = false
    private var released = false

    /** Initial state: the module has not recorded yet, so the own reader starts. */
    @Synchronized
    fun begin() {
        if (!admRunning) startOwn()
    }

    @Synchronized
    fun onAdmStart() {
        admRunning = true
        stopOwn()
    }

    /**
     * Only a stop that follows a start hands over: a duplicate does not retry a failed start, so a
     * broken recorder is tried once per module cycle, never in a loop.
     */
    @Synchronized
    fun onAdmStop() {
        if (!admRunning) return
        admRunning = false
        startOwn()
    }

    @Synchronized
    fun release() {
        released = true
        stopOwn()
    }

    private fun startOwn() {
        if (released || ownRunning) return
        val failure =
            try {
                recorder.start()
            } catch (_: Exception) {
                "exception"
            }
        if (failure == null) ownRunning = true else report(failure)
    }

    private fun stopOwn() {
        if (!ownRunning) return
        ownRunning = false
        runCatching { recorder.stop() }
    }
}
