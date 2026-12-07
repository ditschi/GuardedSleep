package org.guardedsleep.app

import android.app.Application
import android.content.Intent
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.FakeAppController
import org.guardedsleep.app.wiring.AlertIntents
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The claim button of the alert notification makes the same call as the alert screen's button. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AlertActionReceiverClaimTest {
    private val controller = FakeAppController()

    @After
    fun restore() {
        AlertActionReceiver.controllerProvider = { it.graph().controller }
    }

    // spec: parent-alerts/claim-from-the-lock-screen
    @Test
    fun theNotificationClaimActionCallsClaimNoiseWithoutUnlocking() {
        AlertActionReceiver.controllerProvider = { controller }
        val context = ApplicationProvider.getApplicationContext<Application>()

        AlertActionReceiver().onReceive(context, Intent(AlertIntents.ACTION_CLAIM))

        assertEquals(listOf("claimNoise"), controller.calls)
    }
}
