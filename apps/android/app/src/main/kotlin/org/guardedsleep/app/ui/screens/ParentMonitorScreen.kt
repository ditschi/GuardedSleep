@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import android.content.res.Configuration
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.AlertChipSpec
import org.guardedsleep.app.ui.common.BannerSpec
import org.guardedsleep.app.ui.common.BatteryReading
import org.guardedsleep.app.ui.common.Clocks
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.common.TalkInterruptEffect
import org.guardedsleep.app.ui.common.ToolRow
import org.guardedsleep.app.ui.common.customPeerName
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.common.rememberWallNow
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Banner
import org.guardedsleep.app.ui.model.BannerKind
import org.guardedsleep.app.ui.model.LevelHistory
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LocalInstant
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.NightSchedule
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.parentBanners
import org.guardedsleep.app.ui.model.rankBanners

enum class ParentSheet {
    SILENCE,
    SNOOZE,
    PROBE,
    READINESS,
    HELP,
    MORE,
    STOP,
    CHOOSE_OTHER,
    BANNERS,
    ALERT_SETTING,
}

/** Bars of the last minute in the sound strip: one per second. */
private const val STRIP_BARS = 60

/** What the monitor local state remembers: the open sheet, the talk hint and the pause Undo. */
@Stable
internal class MonitorUi(initialSheet: ParentSheet?) {
    var sheet by mutableStateOf(initialSheet)
    var talkHint by mutableStateOf<Int?>(null)

    /**
     * Minutes of a pause that may still be undone; set only when no noise event ran at its start.
     */
    var undoMinutes by mutableStateOf<Int?>(null)
}

/** What the monitor knows this frame: the contract, the two clocks, the banners and the strip. */
internal class MonitorFrame(
    val p: ParentMonitorState,
    val app: AppState,
    val settings: SettingsState,
    val elapsed: Long,
    val wall: Long,
    val banners: BannerSpecs,
) {
    val connected = p.link.phase == LinkPhase.CONNECTED

    /** The session's setting; the stored default until the platform has sent one. */
    val runningAlertSetting = p.alertSetting ?: settings.defaultAlertSetting
    val clocks = Clocks(elapsed, wall)
    val snoozed = ((p.snoozedUntilWallMs ?: 0L) - wall) > 0
    val acknowledged = (p.link.acknowledgedUntilElapsedMs ?: 0L) > elapsed
    val name = customPeerName(app.peerName)

    /** Verified once in this session: the link has had contact with the baby unit. */
    val verified = connected || p.link.lastAliveElapsedMs != null
}

/** The banners as copy plus action: the shown ones and the ones folded into "+N more". */
internal class BannerSpecs(val shown: List<BannerSpec>, val folded: List<BannerSpec>)

@Composable
private fun rememberMonitorFrame(controller: AppController, ui: MonitorUi): MonitorFrame {
    val p = controller.parent.collectAsState().value
    val app = controller.app.collectAsState().value
    val settings = controller.settings.collectAsState().value
    val elapsed by rememberElapsedNow()
    val wall by rememberWallNow()
    val snoozed = ((p.snoozedUntilWallMs ?: 0L) - wall) > 0
    val ranked = rankBanners(parentBanners(p, settings.alertStyle, wall))
    val specOf: @Composable (Banner) -> BannerSpec = { b ->
        bannerSpec(
            BannerContext(b, p, settings, wall, snoozed),
            controller,
            onSilence = { ui.sheet = ParentSheet.SILENCE },
            onProbe = { ui.sheet = ParentSheet.PROBE },
        )
    }
    val stack = BannerSpecs(ranked.shown.map { specOf(it) }, ranked.folded.map { specOf(it) })
    return MonitorFrame(p, app, settings, elapsed, wall, stack)
}

/** The strip's bars, one per second; a lost link clears the history and shows flat bars. */
@Composable
private fun rememberStripBars(frame: MonitorFrame, levelHistory: LevelHistory): List<Float> =
    remember(frame.elapsed, frame.connected) {
        if (frame.connected) {
            levelHistory.push(frame.elapsed, frame.p.level)
            levelHistory.bars(frame.elapsed, STRIP_BARS)
        } else {
            levelHistory.clear()
            List(STRIP_BARS) { 0f }
        }
    }

/**
 * S09: the calm parent monitor (`redesign-calm-ui` design sections 3, 6 and 7). The status bar is
 * pinned on top, then the tool row; the middle scrolls (banners, hero line, sound strip, meta
 * line); the dock is pinned at the bottom (Listen, then Talk, Pause and More). Priorities follow
 * `parent-alerts` "Banner priority on the monitor": the ranking is a pure function of the contract,
 * this screen only renders it. [levelHistory] feeds the strip and can be seeded by tests.
 */
@Composable
fun ParentMonitorScreen(
    controller: AppController,
    onSettings: () -> Unit,
    initialSheet: ParentSheet? = null,
    levelHistory: LevelHistory = remember { LevelHistory() },
) {
    val ui = remember { MonitorUi(initialSheet) }
    val frame = rememberMonitorFrame(controller, ui)
    val bars = rememberStripBars(frame, levelHistory)
    // A pause that ends, or a noise event that starts, takes its Undo away.
    LaunchedEffect(frame.p.noiseAlertActive, frame.snoozed) {
        if (frame.p.noiseAlertActive || !frame.snoozed) ui.undoMinutes = null
    }
    TalkInterruptEffect { controller.interruptTalk() }
    ScreenRoot("parent_monitor") {
        Column(Modifier.fillMaxSize()) {
            MonitorTopBars(frame, controller, ui, onSettings)
            // Sheets and dialogs draw inside this box, so their scrim leaves the bar readable.
            Box(Modifier.weight(1f).fillMaxWidth()) {
                MonitorPanes(frame, controller, ui, bars)
                MonitorSheets(frame, controller, ui, onSettings)
            }
        }
    }
}

@Composable
private fun MonitorTopBars(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
    onSettings: () -> Unit,
) {
    val p = frame.p
    val vibrateOnly = frame.settings.alertStyle == AlertStyle.DISCREET
    StatusBar(
        p.link,
        frame.name,
        backgroundProtection = frame.app.backgroundProtection,
        babyBattery =
            p.peer.batteryPct
                .takeIf { frame.connected }
                ?.let { BatteryReading(it, p.peer.charging == true) },
    )
    Spacer(Modifier.height(6.dp))
    ToolRow(
        alert =
            AlertChipSpec(
                vibrateOnly = vibrateOnly,
                iconOnly =
                    vibrateOnly &&
                        frame.banners.shown.any { it.banner.kind == BannerKind.VIBRATE_ONLY },
                onClick = { ui.sheet = ParentSheet.MORE },
            ),
        night = nightControl(frame, controller),
        onSettings = onSettings,
    )
}

/** The night control of the tool row: the current mode and what a tap does. */
@Composable
private fun nightControl(
    frame: MonitorFrame,
    controller: AppController,
): Pair<NightMode, () -> Unit> {
    val env = LocalUiEnv.current
    return frame.settings.nightMode to
        {
            val nowWall = env.wallNow()
            controller.updateSettings {
                NightSchedule.toggled(
                    it,
                    LocalInstant(nowWall, env.zone.getOffset(nowWall).toLong()),
                )
            }
        }
}

@Composable
private fun rememberIsWide(): Boolean {
    val windowWidth = LocalWindowInfo.current.containerSize.width
    val landscape = LocalConfiguration.current.orientation == Configuration.ORIENTATION_LANDSCAPE
    return landscape || with(LocalDensity.current) { windowWidth.toDp() } >= 600.dp
}

/** Middle and dock side by side on a wide screen, else the dock pinned under the middle. */
@Composable
private fun MonitorPanes(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
    bars: List<Float>,
) {
    val middle: @Composable ColumnScope.() -> Unit = { MonitorMiddle(frame, controller, ui, bars) }
    val dock: @Composable ColumnScope.() -> Unit = { MonitorDock(frame, controller, ui) }
    Column(Modifier.fillMaxSize()) {
        if (rememberIsWide()) {
            Row(
                Modifier.weight(1f).fillMaxWidth().padding(16.dp),
                horizontalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Column(
                    Modifier.weight(1f).verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                    content = middle,
                )
                Column(
                    Modifier.weight(1f).verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    content = dock,
                )
            }
        } else {
            Column(
                Modifier.weight(1f)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
                content = middle,
            )
            Column(
                Modifier.fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .padding(bottom = 16.dp, top = 8.dp)
                    .testTag("parent_dock"),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                content = dock,
            )
        }
    }
}
