package org.guardedsleep.app

import org.guardedsleep.app.service.ServiceTypes
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

/**
 * The parent's foreground service type (`parent-alerts`, slice "Setting, disclosure, permission").
 */
class ServiceTypesTest {
    private val both = ServiceTypes.MEDIA or ServiceTypes.MIC

    @Test
    fun theTypeHasMicrophoneOnlyWithSettingAndPermission() {
        // spec: parent-alerts/service-type-follows-setting-and-permission
        assertEquals(both, ServiceTypes.parent(adaptOn = true, micPermitted = true))
        assertEquals(ServiceTypes.MEDIA, ServiceTypes.parent(adaptOn = true, micPermitted = false))
        assertEquals(ServiceTypes.MEDIA, ServiceTypes.parent(adaptOn = false, micPermitted = true))
        assertEquals(ServiceTypes.MEDIA, ServiceTypes.parent(adaptOn = false, micPermitted = false))
    }

    @Test
    fun aGrantOrAnOffSwitchRestartsTheTypeWhenNoAlertIsInFlight() {
        // spec: parent-alerts/permission-granted-later
        assertEquals(
            both,
            ServiceTypes.restartTarget(ServiceTypes.MEDIA, both, alertActive = false),
        )
        // spec: parent-alerts/setting-turned-off-while-running
        assertEquals(
            ServiceTypes.MEDIA,
            ServiceTypes.restartTarget(both, ServiceTypes.MEDIA, alertActive = false),
        )
        assertNull(ServiceTypes.restartTarget(both, both, alertActive = false))
    }

    @Test
    fun theRestartWaitsWhileAnAlertIsInFlight() {
        // spec: parent-alerts/restart-deferred-during-alert
        assertNull(ServiceTypes.restartTarget(ServiceTypes.MEDIA, both, alertActive = true))
        assertNull(ServiceTypes.restartTarget(both, ServiceTypes.MEDIA, alertActive = true))
    }

    @Test
    fun aRefusedTypedStartFallsBackToTheBaseTypeAndMonitoringContinues() {
        // spec: parent-alerts/type-refused-monitoring-continues-failure
        val tried = mutableListOf<Int>()
        val used =
            ServiceTypes.startWithFallback(both, ServiceTypes.MEDIA) {
                tried += it
                if (it and ServiceTypes.MIC != 0) throw SecurityException("no microphone start")
            }
        assertEquals(ServiceTypes.MEDIA, used)
        assertEquals(listOf(both, ServiceTypes.MEDIA), tried)
        // A refusal of the base type itself is not hidden.
        assertThrows(SecurityException::class.java) {
            ServiceTypes.startWithFallback(both, ServiceTypes.MEDIA) { throw SecurityException() }
        }
    }
}
