@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.DevSettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.DevSettingsSection
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/** The dev build's developer sound section (`spike-sound-classification`, slice 6). */
class DevSettingsSectionTest : ShotBase() {
    private class FakeDev(initial: DevSettingsState) : DevSettings {
        val flow = MutableStateFlow(initial)
        val calls = mutableListOf<String>()
        override val state: StateFlow<DevSettingsState>
            get() = flow

        override fun setClassify(on: Boolean) {
            calls += "classify=$on"
            flow.value = flow.value.copy(classify = on)
        }

        override fun setKeepAudio(on: Boolean) {
            calls += "keep=$on"
            flow.value = flow.value.copy(keepAudio = on)
        }

        override fun setKeepAwake(on: Boolean) {
            calls += "awake=$on"
            flow.value = flow.value.copy(keepAwake = on)
        }

        override fun export() {
            calls += "export"
        }

        override fun deleteAll() {
            calls += "delete"
        }
    }

    private fun androidx.compose.ui.test.ComposeUiTest.show(dev: DevSettings?) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) { DevSettingsSection(dev) }
        }
    }

    @Test
    fun bothSwitchesAreOffOnAFreshInstallAndToggleThroughTheContract() = runComposeUiTest {
        // spec: sound-classification/fresh-install-collects-nothing
        val dev = FakeDev(DevSettingsState(engineAvailable = true))
        show(dev)
        onNodeWithTag("dev_sound_classify").assertIsOff()
        onNodeWithTag("dev_sound_keep_audio").assertIsOff()
        onNodeWithTag("dev_sound_classify").performClick()
        onNodeWithTag("dev_sound_classify").assertIsOn()
        onNodeWithTag("dev_sound_keep_audio").performClick()
        onNodeWithTag("dev_sound_keep_audio").assertIsOn()
        onNodeWithTag("dev_sound_export").performClick()
        onNodeWithTag("dev_sound_delete").performClick()
        assertEquals(listOf("classify=true", "keep=true", "export", "delete"), dev.calls)
    }

    @Test
    fun withoutASoundEngineAModelMissingNoteShowsAndClassifyStaysOff() = runComposeUiTest {
        val dev = FakeDev(DevSettingsState(engineAvailable = false))
        show(dev)
        onNodeWithTag("dev_sound_model_missing").assertIsDisplayed()
        onNodeWithTag("dev_sound_classify").performClick()
        assertEquals(emptyList<String>(), dev.calls)
    }

    @Test
    fun theCountsAreShown() = runComposeUiTest {
        show(FakeDev(DevSettingsState(engineAvailable = true, entryCount = 3, snippetCount = 2)))
        onNodeWithTag("dev_sound_counts").assertIsDisplayed()
    }
}
