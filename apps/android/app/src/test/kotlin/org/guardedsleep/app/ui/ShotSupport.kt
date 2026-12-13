package org.guardedsleep.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.runComposeUiTest
import com.github.takahirom.roborazzi.captureRoboImage
import java.util.TimeZone
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.UiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.LocalScannerView
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.robolectric.RuntimeEnvironment

/**
 * Fixed clocks so every screenshot is reproducible: 2026-10-20 02:14:00 UTC, elapsed 1_000_000 ms.
 */
const val ELAPSED = 1_000_000L
const val WALL = 1_792_462_440_000L

val TestEnv =
    UiEnv(
        elapsedNow = { ELAPSED },
        wallNow = { WALL },
        ticking = false,
        reduceMotion = true,
        zone = TimeZone.getTimeZone("UTC"),
        cameraGranted = true,
    )

private val placeholderScanner: @Composable (onCode: (String) -> Unit, modifier: Modifier) -> Unit =
    { _, m ->
        Box(m.background(Color(0xFF1E2A38)))
    }

/** How a screenshot is rendered; [locale] is a qualifier fragment such as "de" or "en-rXA". */
data class ShotLook(
    val locale: String = "en",
    val role: Role? = Role.PARENT,
    val theme: Theme = Theme.DARK,
    val fontScale: Float = 1f,
    val scheme: AppScheme? = null,
)

/**
 * Sets [content] with the test environment and captures it to src/test/screenshots/<name>.png,
 * after [interact] has driven the screen (a click, a scroll) into the state to record.
 */
@OptIn(ExperimentalTestApi::class)
fun shotAfter(
    name: String,
    look: ShotLook = ShotLook(),
    interact: ComposeUiTest.() -> Unit,
    content: @Composable () -> Unit,
) {
    val (locale, role, theme, fontScale, scheme) = look
    TimeZone.setDefault(TimeZone.getTimeZone("UTC"))
    RuntimeEnvironment.setQualifiers("+$locale")
    RuntimeEnvironment.setFontScale(fontScale)
    runComposeUiTest {
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalScannerView provides placeholderScanner,
            ) {
                GuardedSleepTheme(
                    theme,
                    forceDark = role == Role.BABY,
                    scheme = scheme,
                    content = content,
                )
            }
        }
        interact()
        val suffix = if (locale == "en") "" else "_$locale"
        onRoot().captureRoboImage("src/test/screenshots/$name$suffix.png")
    }
}

/** Sets [content] and captures it to src/test/screenshots/<name>.png (see [shotAfter]). */
@OptIn(ExperimentalTestApi::class)
fun shot(name: String, look: ShotLook = ShotLook(), content: @Composable () -> Unit) =
    shotAfter(name, look, {}, content)

/** A monitoring parent whose link dropped half a minute ago (level 1). */
fun disconnectedParent(app: AppState) =
    FakeAppController(
        app = app,
        parent = ParentMonitorState(link = link(LinkPhase.RECONNECTING, 1, 30_000)),
    )

/** The parent monitoring "Nursery", the app state of the monitor test classes. */
val monitoringNursery =
    AppState(
        role = Role.PARENT,
        onboardingDone = true,
        paired = true,
        monitoring = true,
        peerName = "Nursery",
    )

/** A connected parent monitor over [monitoringNursery]. */
fun connectedMonitor(p: ParentMonitorState, settings: SettingsState) =
    FakeAppController(
        app = monitoringNursery,
        parent = p.copy(link = Connected),
        settings = settings,
    )

/** Shows [content] in the dark theme with the fixed test clocks. */
@OptIn(ExperimentalTestApi::class)
fun ComposeUiTest.showDark(content: @Composable () -> Unit) = setContent {
    CompositionLocalProvider(LocalUiEnv provides TestEnv) {
        GuardedSleepTheme(Theme.DARK, content = content)
    }
}

/** A connected parent monitor with the talk coach already seen unless [settings] says otherwise. */
fun connectedParent(
    p: ParentMonitorState = ParentMonitorState(),
    settings: SettingsState = SettingsState(talkCoachSeen = true),
) = connectedMonitor(p, settings)

/** The dark parent monitor over [connectedMonitor], with the talk coach already seen. */
@OptIn(ExperimentalTestApi::class)
fun ComposeUiTest.showConnectedMonitor(p: ParentMonitorState): FakeAppController {
    val c = connectedMonitor(p, SettingsState(talkCoachSeen = true))
    setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
        }
    }
    return c
}

fun str(id: Int, vararg args: Any): String =
    RuntimeEnvironment.getApplication().getString(id, *args)
