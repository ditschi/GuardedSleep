package org.guardedsleep.app.acceptance

import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.TestPhones
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The last used day of a saved pairing (`pairing`), over TestPhones with a manual clock. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LastUsedDayAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private var world: Acceptance? = null

    @Before
    fun grantMicrophone() {
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
    }

    @After fun tearDown() = world?.close() ?: Unit

    private fun connected() =
        Acceptance.pairedAndConnected(tmp.newFolder("phones")).also { world = it }

    // spec: pairing/last-used-updated-by-a-verified-session
    @Test
    fun aVerifiedSessionRecordsTodayOnTheParentAndOnTheBaby() {
        val world = connected()
        world.parent.recordsTodayAsLastUsed()
        world.baby.recordsTodayAsLastUsed()
    }

    // spec: pairing/night-across-midnight
    @Test
    fun aSessionAcrossMidnightRecordsTheNewDay() {
        val world = connected()
        world.parent.recordsTodayAsLastUsed()
        world.parent.timePassesPastMidnight()
        world.parent.recordsTodayAsLastUsed()
        world.baby.recordsTodayAsLastUsed()
    }

    // spec: pairing/last-used-day-stays-private-failure-guard
    @Test
    fun theDayIsNotInTheTextFormOfTheRecord() {
        val day = 20_800
        val text =
            StoredPairing("psk", listOf("wss://fake.example"), true, lastUsedDay = day).toString()
        assertFalse(text, text.contains(day.toString()))
        assertFalse(text, text.contains("lastUsedDay", ignoreCase = true))
    }

    // spec: pairing/last-used-day-stays-private-failure-guard
    @Test
    fun noMessageOfTheSessionCarriesTheDay() {
        val phones = TestPhones.create(tmp.newFolder("raw"))
        val driver = org.guardedsleep.app.fixtures.TestPhonesDriver(phones)
        world = Acceptance.over(driver)
        driver.pairAndConnect()
        val day = phones.lastUsedDayOf(Role.PARENT)
        // The day must exist, or the check below proves nothing.
        assertTrue("the parent wrote no last used day", day != null)
        phones.advance(60_000)
        val frames = phones.carriedFrames
        assertTrue("the session carried no frames", frames.isNotEmpty())
        val dayToken = Regex("(?<![0-9])$day(?![0-9])")
        frames.forEach {
            assertFalse("a frame names the day", it.contains("last_used", ignoreCase = true))
            assertFalse("a frame names the day", it.contains("lastUsed", ignoreCase = true))
            assertFalse("a frame carries the day number", dayToken.containsMatchIn(it))
        }
    }
}
