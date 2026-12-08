package org.guardedsleep.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.wiring.AlertIntents
import org.guardedsleep.app.wiring.ScreenReader

/**
 * Notification buttons: Pause (10 min, no unlock needed), Listen, I'm checking, Keep trying, Stop
 * monitoring. Not exported.
 */
class AlertActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val controller = controllerProvider(context)
        when (intent.action) {
            AlertIntents.ACTION_PAUSE ->
                controller.startPause(PAUSE_MINUTES, ScreenReader.active(context))
            AlertIntents.ACTION_LISTEN -> controller.setListen(ListenMode.ON)
            AlertIntents.ACTION_CLAIM -> controller.claimNoise()
            AlertIntents.ACTION_ACK -> controller.acknowledgeAlarm()
            AlertIntents.ACTION_KEEP_TRYING -> controller.keepTrying()
            AlertIntents.ACTION_STOP -> controller.stopMonitoring()
        }
    }

    companion object {
        /** The controller the buttons act on; replaced by tests that need no real app graph. */
        internal var controllerProvider: (Context) -> AppController = { it.graph().controller }

        /** One tap pauses for 10 minutes (`parent-alerts` "One tap pauses for 10 minutes"). */
        private const val PAUSE_MINUTES = 10
    }
}
