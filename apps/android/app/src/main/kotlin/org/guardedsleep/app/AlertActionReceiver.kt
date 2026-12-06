package org.guardedsleep.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.wiring.AlertIntents
import org.guardedsleep.app.wiring.ScreenReader

/** Notification buttons: Pause (10 min, no unlock needed), Listen, I'm checking. Not exported. */
class AlertActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val controller = context.graph().controller
        when (intent.action) {
            AlertIntents.ACTION_PAUSE ->
                controller.startPause(PAUSE_MINUTES, ScreenReader.active(context))
            AlertIntents.ACTION_LISTEN -> controller.setListen(ListenMode.ON)
            AlertIntents.ACTION_ACK -> controller.acknowledgeAlarm()
        }
    }

    private companion object {
        /** One tap pauses for 10 minutes (`parent-alerts` "One tap pauses for 10 minutes"). */
        const val PAUSE_MINUTES = 10
    }
}
