package org.guardedsleep.app.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import org.guardedsleep.app.ui.model.AppController

/**
 * The screen flash (`parent-alerts` "Screen flash option"): a full-screen bright layer while the
 * platform says it is lit. It takes no touches, so the alert screen stays usable under it, and it
 * is white on purpose: the safety colours never come from the colour scheme.
 */
@Composable
fun ScreenFlashOverlay(controller: AppController) {
    val lit by controller.flashLit.collectAsState()
    if (lit) Box(Modifier.fillMaxSize().background(Color.White).testTag("screen_flash_overlay"))
}
