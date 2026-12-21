@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.app.Application
import android.content.ComponentName
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.DevSettingsSection
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Test
import org.robolectric.Shadows.shadowOf

/** Alpha and release builds show no developer settings, whatever the controller offers. */
class DevSettingsReleaseTest : ShotBase() {
    @Test
    fun theReleaseSectionRendersNothing() {
        // The release variant has no ui-test-manifest, which declares the test activity.
        val app = ApplicationProvider.getApplicationContext<Application>()
        shadowOf(app.packageManager)
            .addActivityIfNotPresent(
                ComponentName(app.packageName, ComponentActivity::class.java.name)
            )
        renders()
    }

    private fun renders() = runComposeUiTest {
        // spec: sound-classification/alpha-shows-no-developer-settings
        // spec: sound-classification/release-build-has-no-review-screen
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { DevSettingsSection(null) }
            }
        }
        for (tag in
            listOf(
                "dev_sound_classify",
                "dev_sound_keep_audio",
                "dev_sound_export",
                "dev_sound_delete",
                "dev_review_open",
                "dev_review_section",
            )) {
            onNodeWithTag(tag).assertDoesNotExist()
        }
    }
}
