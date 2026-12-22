package org.guardedsleep.app

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.guardedsleep.app.settings.NightClock
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.LocalInstant
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.NightSchedule
import org.guardedsleep.app.ui.model.NightWindow
import org.guardedsleep.app.ui.model.SettingsState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * `ui-appearance` "Night mode" and "Automatic night mode by time": the window logic (midnight wrap,
 * manual override until the next boundary), its ticking flow and the stored choice.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class NightModeTest {
    @get:Rule val tmp = TemporaryFolder()

    private companion object {
        const val MIN = 60_000L
        const val DAY = 24 * 60 * MIN
        const val FROM = 21 * 60
        const val TO = 7 * 60

        /** Local clock time on day [day] (UTC, offset 0). */
        fun at(day: Int, hour: Int, minute: Int = 0, second: Int = 0) =
            day * DAY + (hour * 60L + minute) * MIN + second * 1000L

        fun auto() = SettingsState(nightMode = NightMode.AUTO)

        fun active(s: SettingsState, now: Long, offset: Long = 0) =
            NightSchedule.isActive(s, LocalInstant(now, offset))
    }

    // ---- the window --------------------------------------------------------------------------

    @Test
    fun aWindowThatEndsBeforeItStartsWrapsPastMidnight() {
        fun on(h: Int, m: Int = 0) = NightWindow(FROM, TO).contains(h * 60 + m)
        assertTrue(on(21))
        assertTrue(on(23, 59))
        assertTrue(on(0))
        assertTrue(on(3))
        assertTrue(on(6, 59))
        assertFalse("the end is exclusive", on(7))
        assertFalse(on(12))
        assertFalse(on(20, 59))
    }

    @Test
    fun aWindowWithinOneDayDoesNotWrap() {
        assertTrue(NightWindow(13 * 60, 15 * 60).contains(14 * 60))
        assertFalse(NightWindow(13 * 60, 15 * 60).contains(15 * 60))
        assertFalse(NightWindow(13 * 60, 15 * 60).contains(2 * 60))
    }

    @Test
    fun anEmptyWindowIsNeverOnAndHasNoBoundary() {
        assertFalse(NightWindow(8 * 60, 8 * 60).contains(8 * 60))
        assertNull(
            NightSchedule.nextBoundaryWallMs(NightWindow(8 * 60, 8 * 60), LocalInstant(at(3, 8), 0))
        )
    }

    @Test
    fun theNextBoundaryIsTheNextStartOrEndStrictlyAfterNow() {
        fun next(now: Long) =
            NightSchedule.nextBoundaryWallMs(NightWindow(FROM, TO), LocalInstant(now, 0))
        assertEquals(at(5, 21), next(at(5, 12)))
        assertEquals(at(6, 7), next(at(5, 22)))
        assertEquals(at(5, 7), next(at(5, 3)))
        assertEquals("exactly at the end the next one is the start", at(5, 21), next(at(5, 7)))
        assertEquals("exactly at the start the next one is the end", at(6, 7), next(at(5, 21)))
        assertEquals(at(5, 21), next(at(5, 20, 59, 59)))
    }

    @Test
    fun theLocalZoneOffsetShiftsTheWindow() {
        val plus2 = 2 * 60 * MIN
        // 19:00 UTC is 21:00 in UTC+2: night mode is on; at 18:59 UTC it is not.
        assertTrue(active(auto(), at(5, 19), plus2))
        assertFalse(active(auto(), at(5, 18, 59), plus2))
        assertEquals(
            at(5, 19),
            NightSchedule.nextBoundaryWallMs(NightWindow(FROM, TO), LocalInstant(at(5, 12), plus2)),
        )
        // Before 1970 the day still wraps correctly.
        assertTrue(active(auto(), -3 * 60 * MIN))
    }

    @Test
    fun offAndOnIgnoreTheWindow() {
        assertFalse(active(SettingsState(nightMode = NightMode.OFF), at(5, 22)))
        assertTrue(active(SettingsState(nightMode = NightMode.ON), at(5, 12)))
    }

    @Test
    fun pickingAModeOrChangingTheWindowKeepsTheRest() {
        val picked = NightSchedule.withMode(auto(), NightMode.ON)
        assertEquals(NightMode.ON, picked.nightMode)
        val moved = NightSchedule.withWindow(auto(), NightWindow(22 * 60, 6 * 60))
        assertEquals(22 * 60, moved.nightFromMinute)
        assertEquals(6 * 60, moved.nightToMinute)
        assertEquals(NightMode.AUTO, moved.nightMode)
    }

    @Test
    fun aMinuteOutsideTheDayFallsBackToTheDefault() {
        assertEquals(NightWindow(5, 6), NightSchedule.normalized(NightWindow(5, 6)))
        assertEquals(NightWindow(FROM, TO), NightSchedule.normalized(NightWindow(-1, 1440)))
    }

    @Test
    fun theDefaultsAreOffWithTheEveningWindow() {
        val s = SettingsState()
        assertEquals(NightMode.OFF, s.nightMode)
        assertEquals(21 * 60, s.nightFromMinute)
        assertEquals(7 * 60, s.nightToMinute)
        assertFalse(active(s, at(5, 23)))
    }

    // ---- the ticking flow --------------------------------------------------------------------

    @Test
    fun theFlowEmitsAgainAtTheWindowBoundary() = runTest {
        val start = at(5, 20, 59, 30)
        val settings = MutableStateFlow(auto())
        val seen = mutableListOf<Boolean>()
        backgroundScope.launch {
            NightClock.active(settings, { start + testScheduler.currentTime }, { 0L }).toList(seen)
        }
        runCurrent()
        assertEquals(listOf(false), seen)
        advanceTimeBy(29_000)
        runCurrent()
        assertEquals(listOf(false), seen)
        advanceTimeBy(1_500)
        runCurrent()
        assertEquals(listOf(false, true), seen)
    }

    @Test
    fun theFlowFollowsTheSettingAndTheWindow() = runTest {
        val start = at(5, 23)
        val settings = MutableStateFlow(SettingsState())
        val seen = mutableListOf<Boolean>()
        backgroundScope.launch {
            NightClock.active(settings, { start + testScheduler.currentTime }, { 0L }).toList(seen)
        }
        runCurrent()
        settings.value = SettingsState(nightMode = NightMode.ON)
        runCurrent()
        settings.value = SettingsState(nightMode = NightMode.OFF)
        runCurrent()
        // Automatic at 23:00 is inside the window.
        settings.value = auto()
        runCurrent()
        assertEquals(listOf(false, true, false, true), seen)
        // At 07:00 the window ends.
        advanceTimeBy(8 * 60 * MIN + 1_000)
        runCurrent()
        assertEquals(listOf(false, true, false, true, false), seen)
        // At 21:00 the window starts.
        advanceTimeBy(14 * 60 * MIN)
        runCurrent()
        assertEquals(listOf(false, true, false, true, false, true), seen)
    }

    // ---- the stored choice -------------------------------------------------------------------

    private fun store(name: String, scope: CoroutineScope) =
        PreferenceDataStoreFactory.create(scope = scope) { File(tmp.root, "$name.preferences_pb") }

    @Test
    fun theNameOfThisDeviceSurvivesARestart() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val ds = store("device-name", scope)
        assertEquals("", SettingsRepository(ds, scope).current.settings.deviceName)
        SettingsRepository(ds, scope).update {
            it.copy(settings = it.settings.copy(deviceName = "Mum"))
        }
        assertEquals("Mum", SettingsRepository(ds, scope).current.settings.deviceName)
    }

    @Test
    fun theChoiceAndWindowSurviveARestart() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val ds = store("night", scope)
        val repo = SettingsRepository(ds, scope)
        assertEquals(NightMode.OFF, repo.current.settings.nightMode)
        val chosen =
            SettingsState(
                nightMode = NightMode.AUTO,
                nightFromMinute = 22 * 60 + 30,
                nightToMinute = 6 * 60,
            )
        repo.update { it.copy(settings = chosen) }
        val back = SettingsRepository(ds, scope).current.settings
        assertEquals(chosen.nightMode, back.nightMode)
        assertEquals(chosen.nightFromMinute, back.nightFromMinute)
        assertEquals(chosen.nightToMinute, back.nightToMinute)
    }

    @Test
    fun anOverrideStoredByAnOlderVersionIsIgnoredAndDropped() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val ds = store("old-override", scope)
        runBlocking {
            ds.edit {
                it[stringPreferencesKey("night_mode")] = "AUTO"
                it[booleanPreferencesKey("night_override_on")] = true
                it[longPreferencesKey("night_override_until_wall")] = 1_234_567L
            }
        }
        val s = SettingsRepository(ds, scope).current.settings
        assertEquals(NightMode.AUTO, s.nightMode)
        val keys = runBlocking { ds.data.first().asMap().keys.map { it.name } }
        assertFalse("night_override_on" in keys)
        assertFalse("night_override_until_wall" in keys)
    }

    @Test
    fun anUnknownModeOrAMinuteOutsideTheDayReadsAsTheDefault() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val ds = store("bad", scope)
        runBlocking {
            ds.edit {
                it[stringPreferencesKey("night_mode")] = "twilight"
                it[intPreferencesKey("night_from_minute")] = 9999
                it[intPreferencesKey("night_to_minute")] = -5
            }
            ds.data.first()
        }
        val s = SettingsRepository(ds, scope).current.settings
        assertEquals(NightMode.OFF, s.nightMode)
        assertEquals(21 * 60, s.nightFromMinute)
        assertEquals(7 * 60, s.nightToMinute)
    }
}
