package org.guardedsleep.app.journey

import java.io.File
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Ignore
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.Suite
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/**
 * The writer check. It runs last in [JourneySuite], after every journey class: the recorder is
 * process-wide, so the check is only complete once all journey classes ran, and Gradle's class
 * order is not under our control (it used to run inside `UiJourneyTest` and failed when that class
 * ran before the others).
 *
 * Every leaf field of the app, parent, baby and pairing state reached a non-default value in some
 * journey, or is on the allowlist with a reason. Settings are not checked: they are inputs the user
 * writes on the Settings screen, not platform-written state.
 *
 * It runs under Robolectric with the journeys' configuration: the recorder is an object, and a
 * plain runner would load its own, empty copy of it outside the Robolectric sandbox.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w1600dp-h900dp-xxhdpi")
class WriterCheckTest {
    /** A journey class missing from the suite would silently never run in Gradle. */
    @Test
    fun everyJourneyClassIsInTheSuite() {
        val name = WriterCheckTest::class.java.`package`.name
        // The sandbox classloader serves the test classes directory as a resource.
        val url =
            checkNotNull(
                WriterCheckTest::class.java.classLoader.getResource(name.replace('.', '/'))
            )
        val pkg = File(url.toURI())
        val onDisk =
            pkg.list()
                .orEmpty()
                .filter { it.endsWith("JourneyTest.class") }
                .map {
                    "$name.${it.removeSuffix(".class")}"
                }
        assertTrue("no journey classes found under $pkg", onDisk.isNotEmpty())
        val listed = JourneySuite.journeyClasses.map { it.name }
        val annotated =
            JourneySuite::class.java.getAnnotation(Suite.SuiteClasses::class.java).value.map {
                it.java.name
            }
        assertEquals(
            "journey classes missing from JourneySuite.journeyClasses",
            emptyList<String>(),
            onDisk - listed.toSet(),
        )
        assertEquals(
            "journey classes missing from @Suite.SuiteClasses",
            emptyList<String>(),
            onDisk - annotated.toSet(),
        )
    }

    @Test
    fun everyStateFieldIsWrittenByAJourney() {
        val journeys =
            JourneySuite.journeyClasses
                .flatMap { it.methods.toList() }
                .filter {
                    it.isAnnotationPresent(Test::class.java) &&
                        !it.isAnnotationPresent(Ignore::class.java) &&
                        !it.name.startsWith("zz")
                }
        // A filtered run or a failed journey leaves the record incomplete: that is reported by the
        // failed journey, not by this check.
        assumeTrue(
            "the writer check needs every journey to have passed in this run",
            StateRecorder.journeysPassed() >= journeys.size,
        )
        val unseen = StateRecorder.unseen(ROOTS).filterNot { it in WriterAllowlist.entries }
        assertEquals(
            "fields no journey ever wrote to a non-default value (write them or add an allowlist " +
                "entry with a reason): $unseen",
            emptyList<String>(),
            unseen,
        )
        val all = StateRecorder.allPaths(ROOTS)
        val seen = StateRecorder.seenPaths()
        assertEquals(
            "allowlist entries for fields that no longer exist",
            emptyList<String>(),
            WriterAllowlist.entries.keys.filter { it !in all },
        )
        assertEquals(
            "allowlisted fields a journey now writes (remove the entry)",
            emptyList<String>(),
            WriterAllowlist.entries.keys.filter { it in seen },
        )
    }

    private companion object {
        val ROOTS =
            listOf(
                AppState::class.java,
                ParentMonitorState::class.java,
                BabyMonitorState::class.java,
                PairingState::class.java,
            )
    }
}
