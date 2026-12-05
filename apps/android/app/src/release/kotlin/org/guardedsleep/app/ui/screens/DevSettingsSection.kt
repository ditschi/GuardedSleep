package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import org.guardedsleep.app.ui.model.DevSettings

/** Alpha and release builds show no developer settings (`spike-sound-classification`). */
@Composable
internal fun DevSettingsSection(@Suppress("UNUSED_PARAMETER") settings: DevSettings?) = Unit
