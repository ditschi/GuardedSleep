package org.guardedsleep.app

import android.app.Application
import android.app.NotificationManager
import android.content.ComponentName
import android.content.Intent
import android.content.pm.ServiceInfo
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.service.MonitorService
import org.guardedsleep.app.service.ServiceTypes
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

    // spec: connection-status/swiped-away-parent-app

    // The swipe-away: removing the task ends the activity, never the link service
    // (`connection-status` "Swiped-away parent app"); a guard, the behaviour is built.
    @Test
    fun aParentServiceKeepsRunningWhenTheTaskIsRemoved() {
        val (_, parent) = pair()
        parent.controller.startMonitoring()
        serve(parent)
        val service = Robolectric.buildService(MonitorService::class.java).create().get()
        service.onStartCommand(Intent(app, MonitorService::class.java), 0, 1)
        service.onTaskRemoved(Intent(app, MonitorService::class.java))
        assertEquals(false, shadowOf(service).isStoppedBySelf)
        assertEquals(true, parent.controller.app.value.monitoring)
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

    /** The type of the last `startForeground`; the shadow keeps it in a private field. */
    private fun typeOf(service: MonitorService): Int =
        org.robolectric.shadows.ShadowService::class
            .java
            .getDeclaredField("foregroundServiceType")
            .apply { isAccessible = true }
            .getInt(shadowOf(service))

    private fun parentService(adapt: Boolean, permitted: Boolean): Pair<Unit2, MonitorService> {
        if (permitted) shadowOf(app).grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        val (_, parent) = pair()
        parent.controller.startMonitoring()
        parent.controller.setAdaptStartVolume(adapt)
        serve(parent)
        val service = Robolectric.buildService(MonitorService::class.java).create().get()
        service.onStartCommand(Intent(app, MonitorService::class.java), 0, 1)
        return parent to service
    }

    @Test
    fun theServiceKeepsTheLinkToThePairedDeviceAndDeclaresNoMediaPlayback() {
        // Play names a baby monitor under connectedDevice; mediaPlayback is for users' own media.
        val info =
            app.packageManager.getServiceInfo(ComponentName(app, MonitorService::class.java), 0)
        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE or
                ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            info.foregroundServiceType,
        )
        assertEquals(
            ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE,
            typeOf(parentService(adapt = false, permitted = true).second),
        )
    }

    @Test
    fun theParentServiceHasTheMicrophoneTypeWithSettingAndPermission() {
        // spec: parent-alerts/service-type-follows-setting-and-permission
        val (_, service) = parentService(adapt = true, permitted = true)
        assertEquals(ServiceTypes.DEVICE or ServiceTypes.MIC, typeOf(service))
    }

    @Test
    fun theParentServiceHasNoMicrophoneTypeWithoutThePermission() {
        // spec: parent-alerts/service-type-follows-setting-and-permission
        assertEquals(
            ServiceTypes.DEVICE,
            typeOf(parentService(adapt = true, permitted = false).second),
        )
    }

    @Test
    fun theParentServiceHasNoMicrophoneTypeWithTheSettingOff() {
        // spec: parent-alerts/service-type-follows-setting-and-permission
        assertEquals(
            ServiceTypes.DEVICE,
            typeOf(parentService(adapt = false, permitted = true).second),
        )
    }

    @Test
    fun aGrantMadeInTheSystemSettingsIsPickedUpWhenTheAppComesBack() {
        // spec: parent-alerts/permission-granted-later
        val (parent, service) = parentService(adapt = true, permitted = false)
        assertEquals(ServiceTypes.DEVICE, typeOf(service))
        shadowOf(app).grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        parent.controller.onForeground()
        await("the microphone type came") {
            org.robolectric.shadows.ShadowLooper.idleMainLooper()
            typeOf(service) == (ServiceTypes.DEVICE or ServiceTypes.MIC)
        }
    }

    @Test
    fun turningTheSettingOffWhileRunningDropsTheMicrophoneType() {
        // spec: parent-alerts/setting-turned-off-while-running
        val (parent, service) = parentService(adapt = true, permitted = true)
        assertEquals(ServiceTypes.DEVICE or ServiceTypes.MIC, typeOf(service))
        parent.controller.setAdaptStartVolume(false)
        await("the type fell back") {
            org.robolectric.shadows.ShadowLooper.idleMainLooper()
            typeOf(service) == ServiceTypes.DEVICE
        }
    }

    @Test
    fun theSettingIsStoredOnThisDeviceOnly() {
        // spec: parent-alerts/turn-off
        val (_, before) = pair()
        before.controller.setAdaptStartVolume(true)
        val restarted =
            unit(
                "adapt-restarted",
                null,
                UnitOptions(settings = before.settings, pairings = before.pairings),
            )
        assertEquals(true, restarted.controller.settings.value.adaptStartVolume)
        // Not in the pairing material (the sealed entry holds no such flag).
        assertEquals(false, before.pairings.toString().contains("adapt", ignoreCase = true))
    }
}
