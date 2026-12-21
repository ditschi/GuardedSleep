package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.Role
import org.junit.Test

/**
 * `simplify-navigation` slice 2 (`device-setup`): one gear, `settings_gear`, on Home and on both
 * monitors, and a More sheet with session actions only. Nodes are selected by id.
 */
class GearJourneyTest : JourneyHost() {
    // spec: device-setup/gear-on-the-monitor
    @Test
    fun homeAndTheParentMonitorShowTheGear() {
        val id = homeWithSavedConnections(Role.PARENT, 1).first()
        assertShown(Device.PARENT, "settings_gear")
        assertNotShown(Device.PARENT, "home_settings")

        startFromHome(Device.PARENT, id)

        awaitShown(Device.PARENT, "settings_gear")
        assertNotShown(Device.PARENT, "parent_settings")
    }

    // spec: device-setup/gear-on-the-monitor
    @Test
    fun homeAndTheBabyMonitorShowTheGear() {
        val id = homeWithSavedConnections(Role.BABY, 1).first()
        assertShown(Device.BABY, "settings_gear")

        startFromHome(Device.BABY, id)

        awaitShown(Device.BABY, "settings_gear")
        assertNotShown(Device.BABY, "baby_settings")
    }

    // spec: device-setup/more-sheet-without-settings
    // spec: ui-appearance/monitor-without-the-choice
    @Test
    fun theRunningMoreSheetListsSessionActionsAndNoSettingsOrNightChoice() {
        val id = homeWithSavedConnections(Role.PARENT, 1).first()
        startFromHome(Device.PARENT, id)

        tap(Device.PARENT, "parent_overflow")
        awaitShown(Device.PARENT, "sheet_more")

        // Stop stays on the monitor behind the sheet; the test alert is in Settings only.
        assertShown(Device.PARENT, "parent_stop")
        assertNotShown(Device.PARENT, "parent_probe")
        assertShown(Device.PARENT, "monitor_more_rename")
        val tags = tagsOn(Device.PARENT)
        assert(tags.none { it == "parent_settings" || it.startsWith("more_night") }) {
            "no Settings row or night choice in $tags"
        }
    }

    // spec: connection-status/settings-opened-while-monitoring
    @Test
    fun theBarStaysInSettingsWhileMonitoring() {
        val id = homeWithSavedConnections(Role.PARENT, 1).first()
        startFromHome(Device.PARENT, id)
        awaitShown(Device.PARENT, "parent_bar")

        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_this_device")
        assertShown(Device.PARENT, "parent_bar")
    }
}
