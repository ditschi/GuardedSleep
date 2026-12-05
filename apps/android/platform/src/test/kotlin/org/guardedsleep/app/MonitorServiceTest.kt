package org.guardedsleep.app

import android.app.Application
import android.app.NotificationManager
import android.content.Intent
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.service.MonitorService
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.PlatformServices
import org.guardedsleep.app.wiring.PlatformServicesProvider
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The process object graph the service reads, set by each test (the app module does it for real).
 */
class ServiceTestApp : Application(), PlatformServicesProvider {
    override val services: PlatformServices
        get() = checkNotNull(current) { "the test set no services" }

    companion object {
        @Volatile var current: PlatformServices? = null
    }
}

/** What the foreground monitor service answers to a start and how it ends (`link-supervision`). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34], application = ServiceTestApp::class)
class MonitorServiceTest : LinkHarness() {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private fun serve(u: Unit2) {
        ServiceTestApp.current =
            object : PlatformServices {
                override val settings = u.settings
                override val controller = u.controller
                override val entryPoints = FakeEntryPoints
            }
    }

    @Test
    fun aBabyWithoutAReadablePairingPostsTheResumePromptOnceAndTheServiceEnds() {
        // spec: link-supervision/baby-cannot-restart-monitoring-failure
        val baby = unit("nopair", Role.BABY)
        baby.settings.update { it.copy(role = Role.BABY, monitoringActive = true) }
        serve(baby)
        val service = Robolectric.buildService(MonitorService::class.java).create().get()
        val result = service.onStartCommand(Intent(app, MonitorService::class.java), 0, 1)
        val manager = app.getSystemService(NotificationManager::class.java)
        assertEquals(1, manager.activeNotifications.count { it.id == StatusNotifier.ID_RESUME })
        assertEquals(true, shadowOf(service).isStoppedBySelf)
        assertEquals(android.app.Service.START_NOT_STICKY, result)
    }

    @Test
    fun aParentServiceIsStickyUntilItIsStopped() {
        // spec: link-supervision/parent-service-is-sticky
        val (_, parent) = pair()
        parent.controller.startMonitoring()
        serve(parent)
        val service = Robolectric.buildService(MonitorService::class.java).create().get()
        assertEquals(
            android.app.Service.START_STICKY,
            service.onStartCommand(Intent(app, MonitorService::class.java), 0, 1),
        )
        val stop = Intent(app, MonitorService::class.java).setAction(MonitorService.ACTION_STOP)
        assertEquals(android.app.Service.START_NOT_STICKY, service.onStartCommand(stop, 0, 2))
    }

    @Test
    fun aRestartWithoutAnIntentResumesTheStoredPairingAndPostsTheNotificationAgain() {
        // spec: parent-alerts/app-killed-by-the-system
        val (_, before) = pair()
        // The restarted process: a new controller over the same stored settings and pairing.
        val restarted =
            unit(
                "restarted",
                null,
                UnitOptions(settings = before.settings, pairings = before.pairings),
            )
        serve(restarted)
        val service = Robolectric.buildService(MonitorService::class.java).create().get()
        val result = service.onStartCommand(null, 0, 1)
        assertEquals(android.app.Service.START_STICKY, result)
        await("the stored pairing resumed monitoring") { restarted.controller.app.value.monitoring }
        val manager = app.getSystemService(NotificationManager::class.java)
        assertEquals(1, manager.activeNotifications.count { it.id == StatusNotifier.ID_STATUS })
    }
}
