package org.guardedsleep.app.acceptance

import java.io.File
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.RiskView
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * "Also alert on my watch and wearables" never makes a setting safer, and an absent watch delays
 * nothing (`add-watch-and-assistive-alerts`, `parent-alerts`), at the DSL seam over
 * [org.guardedsleep.app.fixtures.TestPhones].
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class WearablesSettingTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        world = Acceptance.pairedAndConnected(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    /**
     * A fresh pair with the switch set to [on] and stored across an app restart; the view of
     * picking "Vibrate only". The warning shows once per setting and device, so each run needs its
     * own pair.
     */
    private fun vibrateOnlyViewWith(on: Boolean): RiskView {
        val pair = Acceptance.pairedAndConnected(tmp.newFolder())
        try {
            pair.parent.alertsOnWearables(on)
            pair.parent.restarts()
            pair.parent.starts()
            pair.parent.hasAlertWearables(on)
            return pair.parent.picksAndSeesRisk(AlertPresetUi.VIBRATE_ONLY)
        } finally {
            pair.close()
        }
    }

    // spec: parent-alerts/vibrate-only-stays-risky-with-a-watch
    @Test
    fun vibrateOnlyShowsTheSameWarningStateLineAndChipWithAWatch() {
        val without = vibrateOnlyViewWith(on = false)
        val with = vibrateOnlyViewWith(on = true)

        assertTrue(
            "the one-time warning and the chip show",
            without.warningShown && without.chipShown,
        )
        assertEquals("warning, state line setting and chip are the same", without, with)
    }

    // spec: parent-alerts/watch-out-of-range-during-an-alert-failure
    @Test
    fun aMissingWatchBridgeDelaysNoAlertChannel() {
        world.parent.alertsOnWearables(true)
        world.parent.hasAlertWearables(true)
        world.parent.losesWatchBridge()

        world.baby.hearsNoise()
        world.passes(30.seconds)

        world.parent.seesNoiseAlert()
        world.parent.hasStartedItsAlertOnce()
    }
}
