package org.guardedsleep.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import org.guardedsleep.app.BuildConfig
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.OnOverKeyguard
import org.guardedsleep.app.ui.common.ScreenFlashOverlay
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.common.customPeerName
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.common.systemReduceMotion
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.BuildInfo
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.screens.LinkAlarmContent
import org.guardedsleep.app.ui.screens.ManageParentsScreen
import org.guardedsleep.app.ui.screens.NameStepScreen
import org.guardedsleep.app.ui.screens.NoiseAlertContent
import org.guardedsleep.app.ui.screens.PairBabyScreen
import org.guardedsleep.app.ui.screens.PairParentScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.screens.PermissionsScreen
import org.guardedsleep.app.ui.screens.PlacesFullScreen
import org.guardedsleep.app.ui.screens.RemovedScreen
import org.guardedsleep.app.ui.screens.RoleScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.screens.SetupScreen
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme

/** Whole app below MainActivity: role, setup, pairing, home, monitoring, settings. */
@Composable
fun GuardedSleepRoot(controller: AppController) {
    val app by controller.app.collectAsState()
    val settings by controller.settings.collectAsState()
    val env = LocalUiEnv.current
    val systemReduce = systemReduceMotion()
    CompositionLocalProvider(
        LocalUiEnv provides env.copy(reduceMotion = env.reduceMotion || systemReduce)
    ) {
        // The baby phone is always dark (dark-room rules); the parent follows the theme setting.
        // Night mode (Ember) is resolved by the platform for the parent; the baby kiosk and the
        // alert
        // wrapper below never take it.
        val night by controller.nightActive.collectAsState(false)
        GuardedSleepTheme(
            settings.theme,
            forceDark = app.role == Role.BABY,
            scheme = if (night && app.role != Role.BABY) AppScheme.EMBER else null,
        ) {
            AppNavigator(controller)
            ScreenFlashOverlay(controller)
        }
    }
}

private enum class Overlay {
    NONE,
    SETTINGS,
    SETUP,
    MANAGE_PARENTS,
}

/**
 * The local overlays and what they remember: the Settings page survives the set-up check, which
 * replaces it, and a test alert asked for in Settings opens the monitor's test sheet once.
 */
private class Navigation(
    overlayState: MutableState<Overlay>,
    pageState: MutableState<SettingsPage>,
    entryState: MutableState<SettingsPage>,
    probeState: MutableState<Boolean>,
) {
    var overlay by overlayState
    var settingsPage by pageState

    /** The page a link opened Settings on; Back there leaves Settings instead of the overview. */
    var entryPage by entryState
    var openProbe by probeState

    fun openSettings() {
        overlay = Overlay.SETTINGS
    }

    fun openManageParents() {
        overlay = Overlay.MANAGE_PARENTS
    }

    fun closeSettings() {
        settingsPage = SettingsPage.ROOT
        entryPage = SettingsPage.ROOT
        overlay = Overlay.NONE
    }

    fun testAlert() {
        openProbe = true
        closeSettings()
    }

    val inSettings: Boolean
        get() = overlay != Overlay.NONE
}

@Composable
private fun rememberNavigation(): Navigation {
    val overlay = rememberSaveable { mutableStateOf(Overlay.NONE) }
    val page = rememberSaveable { mutableStateOf(SettingsPage.ROOT) }
    val entry = rememberSaveable { mutableStateOf(SettingsPage.ROOT) }
    val probe = remember { mutableStateOf(false) }
    return remember { Navigation(overlay, page, entry, probe) }
}

/** Screens that come before everything else: permissions, the role choice, the locked kiosk. */
private enum class Gate {
    PERMISSIONS,
    ROLE,
    KIOSK,
}

private fun gateOf(app: AppState, baby: BabyMonitorState, settingsOpen: Boolean): Gate? {
    // The first start: no pairing in either role and no role chosen yet.
    val firstStart =
        app.role == null && app.parentConnections.isEmpty() && app.babyConnections.isEmpty()
    return when {
        // One permission screen before anything else, once (`device-setup` "Permissions on first
        // start"); the role choice and the pairing follow without another checklist.
        !app.permissionsIntroDone -> Gate.PERMISSIONS
        // Settings opened from the role choice (before any pairing) shows over it; Back returns.
        firstStart -> if (settingsOpen) null else Gate.ROLE
        isLockedKiosk(app, baby) -> Gate.KIOSK
        else -> null
    }
}

private fun showsOverKeyguard(app: AppState, over: Boolean) =
    over && app.monitoring && app.role != null

private fun isLockedKiosk(app: AppState, baby: BabyMonitorState) =
    app.role == Role.BABY && app.monitoring && baby.kioskLocked

/**
 * The lock wins over an open overlay: once the kiosk is locked the overlay is dropped, so the
 * unlock lands on the baby screen again and never on a list left open (`baby-manage-parents`).
 */
@Composable
private fun CloseWhenKioskLocks(locked: Boolean, nav: Navigation) {
    LaunchedEffect(locked) {
        if (locked && nav.overlay == Overlay.MANAGE_PARENTS) nav.closeSettings()
    }
}

/**
 * Screen choice is a pure function of [AppState]/pairing so process restarts and the platform layer
 * (which owns `monitoring`) can never disagree with the UI. Only settings/setup are local overlays.
 */
@Composable
private fun AppNavigator(controller: AppController) {
    val app by controller.app.collectAsState()
    val pairing by controller.pairing.collectAsState()
    val baby by controller.baby.collectAsState()
    val parent by controller.parent.collectAsState()
    val nav = rememberNavigation()
    // Lives above the home so a cancelled auto-scan does not reopen; a new role or a saved
    // connection starts a fresh entry.
    val autoScanned = rememberAutoScanned(app, pairing)
    BabyInviteEffect(controller, app, pairing)
    CloseSettingsWhenMonitoringEnds(app.monitoring, nav)
    CloseWhenKioskLocks(isLockedKiosk(app, baby), nav)
    val gate = gateOf(app, baby, nav.inSettings)
    val nameStep = rememberNameStep(app, pairing)
    // Over the lock screen nothing but the monitor may show: overlays close on the edge.
    val over = LocalOverKeyguard.current
    OnOverKeyguard { nav.closeSettings() }
    when {
        // The locked phone shows the monitor or the kiosk, whatever else was open (design D3).
        showsOverKeyguard(app, over) -> OverKeyguardMonitor(controller, nav, app.role)
        // First: the baby's step comes before its kiosk lock, and a fresh pairing may already
        // be monitoring.
        nameStep.showing -> NameStepScreen(controller, app, onDone = nameStep.done)
        gate != null -> GateScreen(gate, controller, nav)
        // Before the monitoring screen: the core stopped this parent, so it must never look
        // monitored, even while `app.monitoring` still reads true.
        parent.stopped -> StopCardScreen(controller, parent.placesFull)
        nav.overlay != Overlay.NONE -> OverlayScreen(controller, nav, app.viewRole)
        app.monitoring -> MonitoringScreen(controller, nav, app.role)
        pairing != null ->
            if (app.role == Role.BABY) PairBabyScreen(controller) else PairParentScreen(controller)
        else ->
            HomeScreen(
                controller,
                onSettings = nav::openSettings,
                autoScanned = autoScanned.value,
                onAutoScanned = { autoScanned.value = true },
            )
    }
}

private val ParentMonitorState.stopped
    get() = placesFull || removed

/** The two stop cards of a parent the core stopped; places full comes first. */
@Composable
private fun StopCardScreen(controller: AppController, placesFull: Boolean) =
    if (placesFull) PlacesFullScreen(controller) else RemovedScreen(controller)

/** Whether the name step shows, and how it ends. */
private class NameStep(val showing: Boolean, val done: () -> Unit)

/**
 * The name step shows while the pairing reads PAIRED and ends only with Done; the flag resets when
 * the phase leaves PAIRED so the next pairing asks again.
 */
@Composable
private fun rememberNameStep(app: AppState, pairing: PairingState?): NameStep {
    val paired = pairing?.phase == PairingPhase.PAIRED
    var done by remember { mutableStateOf(false) }
    LaunchedEffect(paired) { if (!paired) done = false }
    return NameStep(paired && !done && app.connections.any { it.selected }) { done = true }
}

/**
 * Monitoring ending (the stop, a stop from the other side) closes Settings, so the app lands on
 * Home and Settings reopens on its overview (`device-setup`, "Monitoring ends under Settings").
 */
@Composable
private fun CloseSettingsWhenMonitoringEnds(monitoring: Boolean, nav: Navigation) {
    var was by remember { mutableStateOf(monitoring) }
    LaunchedEffect(monitoring) {
        // Settings, the tone picker and the set-up check are all reached from Settings; a scan or
        // another screen is not ours to dismiss.
        val ended = was && !monitoring
        if (ended && nav.inSettings) nav.closeSettings()
        was = monitoring
    }
}

/**
 * Any open scan screen (the auto-scan itself or the home button) counts as this entry's scan, so
 * cancelling it does not rescan.
 */
@Composable
private fun rememberAutoScanned(app: AppState, pairing: PairingState?): MutableState<Boolean> {
    val autoScanned =
        rememberSaveable(app.role, app.parentConnections.isEmpty()) { mutableStateOf(false) }
    LaunchedEffect(pairing != null) { if (pairing != null) autoScanned.value = true }
    return autoScanned
}

private fun AppState.awaitsBabyInvite(pairing: PairingState?, opened: Boolean) =
    role == Role.BABY &&
        permissionsIntroDone &&
        babyConnections.isEmpty() &&
        !monitoring &&
        pairing == null &&
        !opened

/**
 * The baby unit's first start goes straight to its invite once, as the old post-role checklist did;
 * cancelling lands on Home, which never reopens it for this entry.
 */
@Composable
private fun BabyInviteEffect(controller: AppController, app: AppState, pairing: PairingState?) {
    var opened by
        rememberSaveable(app.role, app.babyConnections.isEmpty()) { mutableStateOf(false) }
    LaunchedEffect(app.role, app.babyConnections.isEmpty(), app.permissionsIntroDone) {
        if (app.awaitsBabyInvite(pairing, opened)) {
            opened = true
            controller.startPairing()
        }
    }
}

@Composable
private fun GateScreen(gate: Gate, controller: AppController, nav: Navigation) {
    when (gate) {
        Gate.PERMISSIONS -> PermissionsScreen(controller)
        Gate.ROLE -> RoleScreen(controller, onSettings = nav::openSettings)
        Gate.KIOSK -> BabyKioskScreen(controller)
    }
}

/** Settings and the set-up check, each under the parent's status bar. */
@Composable
private fun OverlayScreen(controller: AppController, nav: Navigation, viewRole: Role) {
    WithStatusBar(controller) {
        when (nav.overlay) {
            Overlay.SETUP ->
                SetupScreen(controller, viewRole, onBack = { nav.overlay = Overlay.SETTINGS })
            Overlay.MANAGE_PARENTS -> ManageParentsScreen(controller, onBack = nav::closeSettings)
            else -> SettingsOverlay(controller, nav)
        }
    }
}

@Composable
private fun SettingsOverlay(controller: AppController, nav: Navigation) {
    SettingsScreen(
        controller,
        SettingsCallbacks(
            nav::closeSettings,
            { nav.overlay = Overlay.SETUP },
            nav::testAlert,
        ),
        buildInfo =
            BuildInfo(
                BuildConfig.VERSION_NAME,
                BuildConfig.GIT_COMMIT,
                BuildConfig.GIT_COMMIT_TIME,
            ),
        initialPage = nav.settingsPage,
        entryPage = nav.entryPage,
        onPageChange = { nav.settingsPage = it },
    )
}

@Composable
private fun OverKeyguardMonitor(controller: AppController, nav: Navigation, role: Role?) {
    if (role == Role.PARENT) MonitoringScreen(controller, nav, role)
    else BabyKioskScreen(controller)
}

@Composable
private fun MonitoringScreen(controller: AppController, nav: Navigation, role: Role?) {
    MonitorBackHandler()
    if (role == Role.PARENT) {
        val sheet = if (nav.openProbe) ParentSheet.PROBE else null
        LaunchedEffect(nav.openProbe) { if (nav.openProbe) nav.openProbe = false }
        ParentMonitorScreen(controller, onSettings = nav::openSettings, initialSheet = sheet)
    } else {
        BabyMonitorScreen(
            controller,
            onSettings = nav::openSettings,
            onManageParents = nav::openManageParents,
        )
    }
}

/**
 * Back on the monitor moves the app to the background and keeps monitoring (`ui-appearance` "Back
 * behaviour while monitoring"). Sheets and dialogs register their own handler later, which takes
 * precedence, so back closes them first.
 */
@Composable
private fun MonitorBackHandler() {
    val env = LocalUiEnv.current
    val context = LocalContext.current
    BackHandler {
        val away = env.moveToBackground
        if (away != null) away() else context.findActivity()?.moveTaskToBack(true)
    }
}

/**
 * While the parent monitors, every screen laid over the monitor (Settings, set-up checks) keeps the
 * status bar on top (`connection-status` "Parent ambient bar"). The bar takes the top and side
 * system insets, so the screen below only pads what is left.
 */
@Composable
internal fun WithStatusBar(controller: AppController, content: @Composable () -> Unit) {
    val app by controller.app.collectAsState()
    val parent by controller.parent.collectAsState()
    if (!(app.monitoring && app.role == Role.PARENT)) {
        content()
        return
    }
    Column(
        Modifier.fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .windowInsetsPadding(
                WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)
            )
    ) {
        StatusBar(
            parent.link,
            customPeerName(app.peerName),
            backgroundProtection = app.backgroundProtection,
        )
        Box(Modifier.weight(1f).fillMaxWidth()) { content() }
    }
}

/** S10 full-screen noise alert (shown over the lock screen by AlertActivity). */
@Composable
fun NoiseAlertScreen(controller: AppController, onClose: () -> Unit) {
    AlertTheme(controller) { NoiseAlertContent(controller, onClose) }
}

/** S11 full-screen connection alarm / baby-stopped notice (shown by AlertActivity). */
@Composable
fun LinkAlarmScreen(controller: AppController, onClose: () -> Unit) {
    AlertTheme(controller) { LinkAlarmContent(controller, onClose) }
}

@Composable
private fun AlertTheme(controller: AppController, content: @Composable () -> Unit) {
    // Back on a full-screen alert does nothing: only its buttons end it (`ui-appearance` "Back
    // behaviour while monitoring"), so a stray swipe cannot hide a running alarm.
    BackHandler {}
    val env = LocalUiEnv.current
    val systemReduce = systemReduceMotion()
    CompositionLocalProvider(
        LocalUiEnv provides env.copy(reduceMotion = env.reduceMotion || systemReduce)
    ) {
        // Alerts are dark red on dark in every theme (never a white flash, alpha-ux-flows §6.3).
        GuardedSleepTheme(Theme.DARK, forceDark = true, content = content)
    }
}
