package org.guardedsleep.app.link

import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AmbientResult
import uniffi.guardedsleep_core.LinkInput

/** Runs ambient measurements off the core thread and hands the answer back on it. */
internal class AmbientRelay(
    private val worker: AmbientWorker?,
    private val post: (() -> Unit) -> Unit,
    private val dispatch: (LinkInput) -> Unit,
) {
    fun measure(windowMs: Long) {
        // Gate evidence (debug builds): event names and the outcome kind, never a frame value.
        PocLog.event("ambient_request")
        val w = worker
        if (w == null) {
            logAnswer(AmbientResult.Dropped)
            return
        }
        // After this batch: the alert event of the same step must have opened the flight first.
        post {
            w.measure(windowMs) { result ->
                post {
                    logAnswer(result)
                    when (result) {
                        is AmbientResult.Frames ->
                            dispatch(LinkInput.AmbientFrames(result.values.toList()))
                        AmbientResult.Unavailable -> dispatch(LinkInput.AmbientUnavailable)
                        AmbientResult.Dropped,
                        AmbientResult.Refused -> Unit
                    }
                }
            }
        }
    }

    fun close() {
        worker?.close()
    }

    private fun logAnswer(result: AmbientResult) =
        PocLog.event("ambient_answer", "outcome" to outcomeName(result))

    private fun outcomeName(result: AmbientResult): String =
        when (result) {
            is AmbientResult.Frames -> "frames"
            AmbientResult.Unavailable -> "unavailable"
            AmbientResult.Dropped,
            AmbientResult.Refused -> "dropped"
        }
}
