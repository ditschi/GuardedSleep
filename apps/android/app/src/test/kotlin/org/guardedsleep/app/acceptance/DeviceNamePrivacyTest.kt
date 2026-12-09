package org.guardedsleep.app.acceptance

import android.app.NotificationManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import java.io.File
import org.guardedsleep.app.fixtures.Acceptance
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/**
 * The connection name and the device name stay out of logs, notifications and `toString` (`pairing`
 * "Names are not logged"), and `Build.MODEL` is never read for a name.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class DeviceNamePrivacyTest {
    @get:Rule val tmp = TemporaryFolder()
    private var world: Acceptance? = null

    @Before
    fun grantMicrophone() {
        shadowOf(ApplicationProvider.getApplicationContext<android.app.Application>())
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
    }

    @After fun tearDown() = world?.close() ?: Unit

    // spec: pairing/connection-names-stay-off-the-lock-screen-failure-guard
    @Test
    fun aLockedSessionWithNamedConnectionsLeaksNoNameInLogsNotificationsOrToString() {
        ShadowLog.clear()
        val world = Acceptance.pairedAndConnected(tmp.newFolder("phones")).also { this.world = it }
        world.baby.hasSavedConnectionsNamed("Nursery")
        world.parent.hasSavedConnectionsNamed("Nursery")
        world.baby.hasDeviceNameSetTo("Mum")
        world.parent.hasDeviceNameSetTo("Mum")
        world.parent.locksScreen()
        world.passes(kotlin.time.Duration.parse("30s"))

        val context = ApplicationProvider.getApplicationContext<Context>()
        val notes =
            shadowOf(context.getSystemService(NotificationManager::class.java))
                .allNotifications
                .joinToString("\n") { "${it.extras} ${it.tickerText}" }
        val logs = ShadowLog.getLogs().joinToString("\n") { "${it.tag} ${it.msg} ${it.throwable}" }
        val states =
            listOf(world.baby.me, world.parent.me).flatMap {
                listOf(
                    it.app.value,
                    it.settings.value,
                    it.baby.value,
                    it.parent.value,
                    it.pairing.value,
                )
            }
        for (needle in listOf("Nursery", "Mum")) {
            assertFalse("log shows $needle", logs.contains(needle))
            assertFalse("notification shows $needle", notes.contains(needle))
            states
                .filter { it.toString().contains(needle) }
                .forEach {
                    throw AssertionError("toString of ${it?.javaClass?.simpleName} shows $needle")
                }
        }
    }

    // spec: device-setup/phone-model-is-never-sent
    @Test
    fun noProductionSourceReadsBuildModel() {
        val roots = listOf(File("src/main/kotlin"), File("../platform/src/main/kotlin"))
        val hits =
            roots
                .filter { it.isDirectory }
                .flatMap { it.walkTopDown().filter { f -> f.extension == "kt" }.toList() }
                .filter { f ->
                    f.readLines().any { l ->
                        "Build.MODEL" in l &&
                            !l.trimStart().startsWith("//") &&
                            !l.trimStart().startsWith("*")
                    }
                }
                .map { it.path }
        assertEquals("Build.MODEL is read in $hits", emptyList<String>(), hits)
    }
}
