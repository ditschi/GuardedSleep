package org.guardedsleep.app.link

import org.guardedsleep.app.settings.SettingsRepository

/** The pause and the soft window of an earlier run, shown again after a start or role change. */
internal fun ParentModel.showStored(settingsRepo: SettingsRepository) {
    val s = settingsRepo.current
    showStoredPause(s.pauseUntilWallMs, s.pauseNoiseSeen)
    showStoredSoftWindow(s.softWindowUntilWallMs)
}
