package org.guardedsleep.app.ui.common

import androidx.compose.runtime.compositionLocalOf

/**
 * True while the activity shows over the lock screen; the name accessors then return neutral copy
 * (`lock-screen-status`, design D2 and D5). Defaults to false; the activities provide it.
 */
val LocalOverKeyguard = compositionLocalOf { false }
