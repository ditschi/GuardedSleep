package org.guardedsleep.app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.wiring.AlertIntents

/**
 * Notification buttons: Quiet (10 min, no unlock needed), Listen, I'm going to the child, I'm
 * checking, Keep trying, Stop monitoring. Not exported.
 */
class AlertActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val controller = controllerProvider(context)
        when (intent.action) {
            AlertIntents.ACTION_PAUSE -> controller.startPause()
            AlertIntents.ACTION_LISTEN -> controller.setListen(ListenMode.ON)
            AlertIntents.ACTION_GO_TO_CHILD -> controller.goToTheChild()
            AlertIntents.ACTION_ACK -> controller.acknowledgeAlarm()
            AlertIntents.ACTION_KEEP_TRYING -> controller.keepTrying()
            AlertIntents.ACTION_STOP -> controller.stopMonitoring()
        }
    }

    companion object {
        /** The controller the buttons act on; replaced by tests that need no real app graph. */
        internal var controllerProvider: (Context) -> AppController = { it.graph().controller }
    }
}
