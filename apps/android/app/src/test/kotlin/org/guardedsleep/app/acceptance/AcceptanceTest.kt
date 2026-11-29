package org.guardedsleep.app.acceptance

import java.io.File
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.AcceptanceDevice
import org.guardedsleep.app.fixtures.AcceptanceDriver
import org.guardedsleep.app.fixtures.UnsupportedActionException
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The Kotlin acceptance DSL (`dev-toolchain` "Shared acceptance vocabulary"), layer 1. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        // The setup checklist reads the real permission state, as in the journeys.
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        world = Acceptance.pairedAndConnected(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    // spec: link-supervision/short-outage
    @Test
    fun aBabyWifiDropShorterThanTheAlarmTimeRecoversWithoutAnAlarm() {
        world.baby.losesNetwork(25.seconds)
        world.parent.sees(LinkPhase.RECONNECTING)
        world.parent.hasNoAlarm()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 60.seconds)
        world.parent.seesLevel(0)
        world.parent.hasNoAlarm()
        world.parent.seesLinkRestored()
    }

    // spec: dev-toolchain/new-dsl-action
    @Test
    fun everyPublicDslActionIsDefinedInTheGlossary() {
        val glossary = File(repoRoot(), "openspec/glossary.md").readText()
        val terms = Regex("`([A-Za-z]+)`").findAll(glossary).map { it.groupValues[1] }.toSet()
        val verbs =
            listOf(Acceptance::class.java, AcceptanceDevice::class.java)
                .flatMap { it.declaredMethods.toList() }
                .filter { java.lang.reflect.Modifier.isPublic(it.modifiers) && !it.isSynthetic }
                .map { it.name.substringBefore('-') } // Duration parameters mangle the name
                .filter { '$' !in it && !it.startsWith("get") }
                .toSet()
        val undefined = verbs - terms
        assertTrue("DSL actions missing from openspec/glossary.md: $undefined", undefined.isEmpty())
    }

    // spec: dev-toolchain/unsupported-action
    @Test
    fun anActionTheDriverDoesNotSupportFailsAsUnsupported() {
        val bare = Acceptance.over(NoActionsDriver)
        try {
            bare.baby.networkDown()
            fail("the unsupported action passed")
        } catch (e: UnsupportedActionException) {
            assertTrue(e.message.orEmpty(), "unsupported action" in e.message.orEmpty())
            assertEquals("networkDown", e.action)
        }
    }

    private object NoActionsDriver : AcceptanceDriver {
        override fun controller(role: Role): AppController = error("no controller")

        override fun advance(ms: Long) = Unit

        override fun advanceUntil(what: String, timeoutMs: Long, cond: () -> Boolean) = Unit

        override fun linkLostAlarms(role: Role) = 0
    }

    private fun repoRoot(): File {
        var d: File? = File("").absoluteFile
        while (d != null && !File(d, "openspec/config.yaml").exists()) d = d.parentFile
        return checkNotNull(d) { "repo root not found" }
    }
}
