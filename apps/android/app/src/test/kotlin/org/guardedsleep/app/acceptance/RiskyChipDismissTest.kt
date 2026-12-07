package org.guardedsleep.app.acceptance

import java.io.File
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * The risky chip can be dismissed for the running session (`risky-chip-warn-dismiss`,
 * `parent-alerts` "Alert state line and risky chip"), at the DSL seam over
 * [org.guardedsleep.app.fixtures.TestPhones].
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class RiskyChipDismissTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var phonesDir: File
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
        phonesDir = tmp.newFolder("phones")
        world = Acceptance.pairedAndConnected(phonesDir)
        // The parent's default is "Vibrate only"; the next start runs with it.
        world.parent.choosesDefaultAlertSetting(AlertPresetUi.VIBRATE_ONLY)
        world.parent.stops()
        world.parent.starts()
    }

    @After fun tearDown() = world.close()

    /** Every file under the phones' folder with its bytes: what is stored on the devices. */
    private fun storedFiles(): Map<String, List<Byte>> =
        phonesDir
            .walkTopDown()
            .filter { it.isFile }
            .associate { it.relativeTo(phonesDir).path to it.readBytes().toList() }

    // spec: parent-alerts/dismiss-hides-the-chip-for-the-session
    @Test
    fun dismissHidesTheChipAndKeepsTheSetting() {
        world.parent.hasAlertSetting(AlertPresetUi.VIBRATE_ONLY)
        world.parent.seesRiskyChip()

        world.parent.dismissesRiskyChip()

        world.parent.seesNoRiskyChip()
        world.parent.hasAlertSetting(AlertPresetUi.VIBRATE_ONLY)
    }

    // spec: parent-alerts/chip-returns-at-the-next-start
    @Test
    fun theChipShowsAgainAfterStopAndStart() {
        world.parent.dismissesRiskyChip()
        world.parent.seesNoRiskyChip()

        world.parent.stops()
        world.parent.starts()

        world.parent.hasAlertSetting(AlertPresetUi.VIBRATE_ONLY)
        world.parent.seesRiskyChip()
    }

    // spec: parent-alerts/chip-returns-after-a-switch-back-to-a-risky-setting
    @Test
    fun theChipShowsAgainAfterASwitchAwayAndBackToARiskySetting() {
        world.parent.dismissesRiskyChip()
        world.parent.seesNoRiskyChip()

        world.parent.switchesAlertSetting(AlertPresetUi.SOUND_AND_VIBRATION)
        world.parent.switchesAlertSetting(AlertPresetUi.VIBRATE_ONLY)

        world.parent.hasAlertSetting(AlertPresetUi.VIBRATE_ONLY)
        world.parent.seesRiskyChip()
    }

    // spec: parent-alerts/dismiss-is-never-stored-failure
    @Test
    fun theDismissIsNeverStoredAndAnAppRestartLeavesTheAlertsUnchanged() {
        world.parent.stops()
        world.parent.starts()
        val before = storedFiles()

        world.parent.dismissesRiskyChip()
        world.parent.seesNoRiskyChip()

        assertEquals("a dismiss changes no stored file", before, storedFiles())
        world.parent.restarts()
        world.parent.starts()
        world.parent.hasAlertSetting(AlertPresetUi.VIBRATE_ONLY)
        world.parent.seesRiskyChip()
    }
}
