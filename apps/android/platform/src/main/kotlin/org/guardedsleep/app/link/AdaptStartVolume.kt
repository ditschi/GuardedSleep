package org.guardedsleep.app.link

import java.util.concurrent.Executor
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.media.AmbientCaptureFactory
import org.guardedsleep.app.media.AmbientMeasurer
import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import uniffi.guardedsleep_core.LinkInput

/**
 * The parent's inputs for "Adapt start volume to surroundings": the output route, the setting and
 * the microphone permission. The core decides from them (`parent-alerts`); this only reports.
 */
internal class AdaptStartVolume(
    private val captures: AmbientCaptureFactory?,
    val executor: (() -> Executor)?,
) {
    /** Whether the alert output is the phone's own speaker; the measurer checks it too. */
    @Volatile private var speakerRoute = true

    private val _foregrounds = MutableStateFlow(0)

    /**
     * Counts the times the app came to the foreground; the service re-reads the microphone
     * permission on each (a grant made in the system settings, `parent-alerts`).
     */
    val foregrounds: StateFlow<Int> = _foregrounds

    fun onForeground() {
        _foregrounds.value++
    }

    /** The room measurer of a parent run, or null where nothing is measured. */
    fun measurer(parent: Boolean, flight: AlertFlight): AmbientMeasurer? =
        captures
            ?.takeIf { parent }
            ?.let { AmbientMeasurer(it, { speakerRoute }, flight::inFlightNow) }

    /** The alert output changed; [runner] is the parent's running link, if any. */
    fun onOutput(output: OutputUi, runner: LinkRunner?) {
        speakerRoute = output.route is OutputRouteUi.Phone
        runner?.input(LinkInput.SetSpeakerRoute(speakerRoute))
    }

    /** The route, the setting and the permission as they are now. */
    fun send(runner: LinkRunner, enabled: Boolean) {
        runner.input(LinkInput.SetSpeakerRoute(speakerRoute))
        runner.input(LinkInput.SetAdaptStartVolume(enabled))
        runner.input(LinkInput.SetMicrophoneAllowed(captures?.permitted() == true))
    }

    /** Only the setting and the permission (the setting changed or the app came back). */
    fun sendSetting(runner: LinkRunner, enabled: Boolean) {
        runner.input(LinkInput.SetAdaptStartVolume(enabled))
        runner.input(LinkInput.SetMicrophoneAllowed(captures?.permitted() == true))
    }
}
