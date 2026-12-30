package org.guardedsleep.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowInsetsControllerCompat
import org.guardedsleep.app.R
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.Theme

/**
 * Colours that carry meaning (state), identical in every scheme so a colour always means the same.
 * Group 2 of `redesign-calm-ui` replaces the remaining fills with [SafetyColors].
 */
object StateColors {
    val Green = Color(0xFF1B5E3A)
    val Orange = Color(0xFF8A3F00)
    val Red = Color(0xFF8E1B1B)
    val Grey = Color(0xFF3A3F47)
    val Amber = Color(0xFF6B4E00)
    val OnState = Color(0xFFFFFFFF)

    /** Dark-red alert background (never white). */
    val AlertBackground = Color(0xFF2A0A0A)
    val AlertSurface = Color(0xFF3D1212)

    /** Baby side: black, with marks that stay under the luminance cap. */
    val KioskBlack = Color(0xFF000000)
    /**
     * The status line and the touch-wake text: 4.7:1 on black (`connection-status` "Baby status
     * line"). Text, not a mark, so the mark cap does not apply to it.
     */
    val KioskText = Color(0xFF7D7671)
}

/** One full-screen alert palette: dimmed background, a saturated slab and its light border. */
data class AlertPalette(
    val background: Color,
    val surface: Color,
    val onBackground: Color,
    val onVariant: Color,
    val accent: Color,
    val slab: Color,
    val onSlab: Color,
    val slabBorder: Color,
)

/**
 * The palette the parent monitor takes at escalation level 1 (`connection-status` "Level 1 tints
 * the monitor"): [background] behind everything, [ground] for panels and the dock, [raised] for
 * tiles.
 */
data class WarningPalette(
    val background: Color,
    val ground: Color,
    val raised: Color,
    val text: Color,
    val muted: Color,
    val accent: Color,
)

/**
 * Safety roles and alert palettes (design section 10). They live outside every [ColorScheme]: Dusk,
 * Day and Ember (night mode) all provide this same object, so "orange" and "red" never change
 * meaning or brightness with the scheme. Values are the Dusk tokens of `mockup/gen_css.py`.
 */
object SafetyColors {
    val info = Color(0xFFA9C6EA)
    val infoContainer = Color(0xFF1E2A38)
    /** Text and glyphs drawn on a solid [info] fill. */
    val onInfo = Color(0xFF0F2540)
    val warn = Color(0xFFF0A774)
    val warnContainer = Color(0xFF3E2719)
    val alert = Color(0xFFFF948A)
    val alertContainer = Color(0xFF4A1B1C)
    val linkWarning =
        WarningPalette(
            background = Color(0xFF1C1008),
            ground = Color(0xFF2B190C),
            raised = warnContainer,
            text = Color(0xFFFFF3EA),
            muted = Color(0xFFF0CDB2),
            accent = warn,
        )
    val caution = Color(0xFFE3C978)
    val cautionContainer = Color(0xFF363019)
    /** Used as a dot or glyph only while everything is calm. */
    val ok = Color(0xFF86CFA6)
    val okContainer = Color(0xFF1B2F26)
    /**
     * The grey bar states (stopped, idle): the Dusk surface, fixed so night mode cannot tint it.
     */
    val greyContainer = Color(0xFF322E39)
    val onGrey = Color(0xFFECE6EF)

    /**
     * The baby kiosk mark colours (`connection-status` "Baby unit edge indicator", `ui-appearance`
     * "Kiosk tokens"). At minimum brightness no mark may emit more than [kioskCap] (`#5A1414`) does
     * at normal brightness, so a child's eyes are never lit by one; the state is told by shape and
     * words, not by these hues. Fixed like every safety colour: no scheme or night mode changes
     * them.
     */
    val kioskCap = Color(0xFF5A1414)
    /** The short bar and the chip dot while a parent is listening. */
    val kioskOk = Color(0xFF083320)
    /** The dashed edge, the needs-attention bar and square, the split bar and the chip dot. */
    val kioskWarn = Color(0xFF472400)
    /** The frame from level 2: the brightest colour a mark may have. */
    val kioskAlert = kioskCap

    val kioskMarks = listOf(kioskOk, kioskWarn, kioskAlert)

    val noise =
        AlertPalette(
            background = Color(0xFF250A10),
            surface = Color(0xFF35111A),
            onBackground = Color(0xFFFFF0EE),
            onVariant = Color(0xFFF2C6C0),
            accent = alert,
            slab = Color(0xFF7A1E30),
            onSlab = Color(0xFFFFEAE7),
            slabBorder = alert,
        )
    val noConnection =
        AlertPalette(
            background = Color(0xFF2A0709),
            surface = Color(0xFF3B0B0E),
            onBackground = Color(0xFFFFF0EE),
            onVariant = Color(0xFFF7C6C0),
            accent = alert,
            slab = Color(0xFF8C1D24),
            onSlab = Color(0xFFFFE9E6),
            slabBorder = alert,
        )
    val loudAlarm =
        AlertPalette(
            background = Color(0xFF3A080B),
            surface = Color(0xFF4D0C10),
            onBackground = Color(0xFFFFF3F1),
            onVariant = Color(0xFFFFCFC9),
            accent = Color(0xFFFFA198),
            slab = Color(0xFF951E27),
            onSlab = Color(0xFFFFF1EF),
            slabBorder = Color(0xFFFFB4AB),
        )
    val batteryCritical =
        AlertPalette(
            background = Color(0xFF1F1209),
            surface = Color(0xFF2E1C0F),
            onBackground = Color(0xFFFFF3EA),
            onVariant = Color(0xFFF5D2BB),
            accent = warn,
            slab = Color(0xFF7A3D12),
            onSlab = Color(0xFFFFE9D8),
            slabBorder = warn,
        )
}

/** Not a `ColorScheme` slot on purpose: no scheme may override it. */
val LocalSafetyColors = staticCompositionLocalOf { SafetyColors }

/** The three colour schemes (design section 10). Ember is night mode (`NightMode`). */
enum class AppScheme {
    DUSK,
    DAY,
    EMBER,
}

/** Text-level helper colours that follow the scheme. */
data class AppColors(
    val ok: Color,
    val warn: Color,
    val bad: Color,
    val neutralChip: Color,
    val onNeutralChip: Color,
    val secondaryText: Color,
)

val LocalAppColors = staticCompositionLocalOf { DuskApp }

internal val DuskScheme =
    darkColorScheme(
        primary = Color(0xFFB7A6F5),
        onPrimary = Color(0xFF1B1440),
        primaryContainer = Color(0xFF2F2757),
        onPrimaryContainer = Color(0xFFEDEAF6),
        secondary = Color(0xFFABA4C4),
        onSecondary = Color(0xFF0D0B16),
        secondaryContainer = Color(0xFF2F2757),
        onSecondaryContainer = Color(0xFFEDEAF6),
        tertiary = Color(0xFFB7A6F5),
        onTertiary = Color(0xFF1B1440),
        tertiaryContainer = Color(0xFF2F2757),
        onTertiaryContainer = Color(0xFFEDEAF6),
        background = Color(0xFF0D0B16),
        onBackground = Color(0xFFEDEAF6),
        surface = Color(0xFF0D0B16),
        onSurface = Color(0xFFEDEAF6),
        surfaceVariant = Color(0xFF231D3D),
        onSurfaceVariant = Color(0xFFABA4C4),
        surfaceContainerLow = Color(0xFF17132A),
        surfaceContainer = Color(0xFF231D3D),
        surfaceContainerHigh = Color(0xFF231D3D),
        surfaceContainerHighest = Color(0xFF2F2757),
        error = Color(0xFFFF948A),
        onError = Color(0xFF3B0000),
        errorContainer = Color(0xFF4A1B1C),
        onErrorContainer = Color(0xFFFFDAD6),
        outline = Color(0xFF857DA6),
        outlineVariant = Color(0xFF2F2757),
        scrim = Color(0xFF08060C),
    )

internal val DayScheme =
    lightColorScheme(
        primary = Color(0xFF55429E),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFDFDAF5),
        onPrimaryContainer = Color(0xFF1B1730),
        secondary = Color(0xFF4D4766),
        onSecondary = Color(0xFFFFFFFF),
        secondaryContainer = Color(0xFFDFDAF5),
        onSecondaryContainer = Color(0xFF1B1730),
        tertiary = Color(0xFF55429E),
        onTertiary = Color(0xFFFFFFFF),
        tertiaryContainer = Color(0xFFDFDAF5),
        onTertiaryContainer = Color(0xFF1B1730),
        background = Color(0xFFF9F8FE),
        onBackground = Color(0xFF1B1730),
        surface = Color(0xFFF9F8FE),
        onSurface = Color(0xFF1B1730),
        surfaceVariant = Color(0xFFEAE7F8),
        onSurfaceVariant = Color(0xFF4D4766),
        surfaceContainerLow = Color(0xFFF1EFFB),
        surfaceContainer = Color(0xFFEAE7F8),
        surfaceContainerHigh = Color(0xFFEAE7F8),
        surfaceContainerHighest = Color(0xFFDFDAF5),
        error = Color(0xFFB3261E),
        onError = Color(0xFFFFFFFF),
        errorContainer = Color(0xFFFBDDD9),
        onErrorContainer = Color(0xFF410002),
        outline = Color(0xFF736C93),
        outlineVariant = Color(0xFFDFDAF5),
        scrim = Color(0xFF1B1730),
    )

/** Night mode: red-shifted on black; the dimness comes from the backlight, not from contrast. */
internal val EmberScheme =
    darkColorScheme(
        primary = Color(0xFFD08A6C),
        onPrimary = Color(0xFF1A0703),
        primaryContainer = Color(0xFF2E140D),
        onPrimaryContainer = Color(0xFFE8B19A),
        secondary = Color(0xFFA87365),
        onSecondary = Color(0xFF000000),
        secondaryContainer = Color(0xFF22100C),
        onSecondaryContainer = Color(0xFFDDA08E),
        tertiary = Color(0xFFD08A6C),
        onTertiary = Color(0xFF1A0703),
        tertiaryContainer = Color(0xFF2E140D),
        onTertiaryContainer = Color(0xFFE8B19A),
        background = Color(0xFF000000),
        onBackground = Color(0xFFD19586),
        surface = Color(0xFF000000),
        onSurface = Color(0xFFD19586),
        surfaceVariant = Color(0xFF180B0A),
        onSurfaceVariant = Color(0xFFA87365),
        surfaceContainerLow = Color(0xFF0A0505),
        surfaceContainer = Color(0xFF110807),
        surfaceContainerHigh = Color(0xFF180B0A),
        surfaceContainerHighest = Color(0xFF200F0D),
        error = Color(0xFFE06A5E),
        onError = Color(0xFF1A0703),
        errorContainer = Color(0xFF230807),
        onErrorContainer = Color(0xFFE8B19A),
        outline = Color(0xFF9A5E50),
        outlineVariant = Color(0xFF2E1714),
        scrim = Color(0xFF000000),
    )

private val DuskApp =
    AppColors(
        ok = Color(0xFF86CFA6),
        warn = Color(0xFFF0A774),
        bad = Color(0xFFFF948A),
        neutralChip = Color(0xFF231D3D),
        onNeutralChip = Color(0xFFEDEAF6),
        secondaryText = Color(0xFFABA4C4),
    )
private val DayApp =
    AppColors(
        ok = Color(0xFF12492F),
        warn = Color(0xFF6E3008),
        bad = Color(0xFF7F1A15),
        neutralChip = Color(0xFFEAE7F8),
        onNeutralChip = Color(0xFF1B1730),
        secondaryText = Color(0xFF4D4766),
    )
// Night mode never recolours a status: ok, warn and bad are the fixed Dusk safety values, so chips
// and hints that read AppColors keep the colours of "Night mode never hides safety signals".
private val EmberApp =
    AppColors(
        ok = Color(0xFF86CFA6),
        warn = Color(0xFFF0A774),
        bad = Color(0xFFFF948A),
        neutralChip = Color(0xFF180B0A),
        onNeutralChip = Color(0xFFD19586),
        secondaryText = Color(0xFFA87365),
    )

internal fun AppScheme.colorScheme(): ColorScheme =
    when (this) {
        AppScheme.DUSK -> DuskScheme
        AppScheme.DAY -> DayScheme
        AppScheme.EMBER -> EmberScheme
    }

private fun AppScheme.appColors(): AppColors =
    when (this) {
        AppScheme.DUSK -> DuskApp
        AppScheme.DAY -> DayApp
        AppScheme.EMBER -> EmberApp
    }

/**
 * The bundled typefaces (SIL OFL 1.1, subset to Latin; `apps/web/src/assets/fonts/README.md` holds
 * the provenance): Bricolage Grotesque for headlines and counters, Atkinson Hyperlegible Next for
 * running text. Scripts they lack (Cyrillic, Arabic, Devanagari, CJK) fall back to the system font.
 */
private val Bricolage =
    FontFamily(
        Font(R.font.bricolage_grotesque_bold, FontWeight.Bold),
        Font(R.font.bricolage_grotesque_extrabold, FontWeight.ExtraBold),
    )

private val Atkinson =
    FontFamily(
        Font(R.font.atkinson_hyperlegible_next_regular, FontWeight.Normal),
        Font(R.font.atkinson_hyperlegible_next_medium, FontWeight.Medium),
        Font(R.font.atkinson_hyperlegible_next_semibold, FontWeight.SemiBold),
        Font(R.font.atkinson_hyperlegible_next_bold, FontWeight.Bold),
    )

/**
 * Type scale of design section 10: 12 (caps labels) / 14 (floor for text) / 15 / 16 / 20 / 28 / 52.
 * Tabular numerals everywhere so counters and times do not jump.
 */
internal fun appTypography(): Typography {
    fun style(size: TextUnit, line: TextUnit, weight: FontWeight, caps: Boolean = false) =
        TextStyle(
            fontFamily = Atkinson,
            fontSize = size,
            lineHeight = line,
            fontWeight = weight,
            letterSpacing = if (caps) 1.1.sp else 0.sp,
            fontFeatureSettings = "tnum",
        )
    fun headline(size: TextUnit, line: TextUnit, weight: FontWeight = FontWeight.Bold) =
        style(size, line, weight).copy(fontFamily = Bricolage)
    return Typography(
        displayMedium = headline(52.sp, 52.sp, FontWeight.ExtraBold),
        displaySmall = headline(36.sp, 44.sp),
        headlineMedium = headline(28.sp, 34.sp),
        headlineSmall = headline(20.sp, 26.sp),
        titleLarge = headline(20.sp, 26.sp),
        titleMedium = style(16.sp, 22.sp, FontWeight.SemiBold),
        titleSmall = style(14.sp, 20.sp, FontWeight.SemiBold),
        bodyLarge = style(15.sp, 22.sp, FontWeight.Normal),
        bodyMedium = style(14.sp, 20.sp, FontWeight.Normal),
        bodySmall = style(14.sp, 20.sp, FontWeight.Normal),
        labelLarge = style(14.sp, 20.sp, FontWeight.SemiBold),
        labelMedium = style(12.sp, 16.sp, FontWeight.Bold, caps = true),
        labelSmall = style(12.sp, 16.sp, FontWeight.Bold, caps = true),
    )
}

/**
 * Whether the system bar icons must be dark ("light bars"): only on a light surface behind them.
 * targetSdk 36 draws the app edge to edge, so that surface is the app's own background.
 */
internal fun darkSystemBarIcons(behindBars: Color): Boolean = behindBars.luminance() > 0.5f

/** How many composed screens put a dark background behind the bars, whatever the scheme says. */
private val LocalDarkSurfaces = staticCompositionLocalOf<MutableIntState?> { null }

/** A screen root reports its [background]; a dark one turns the bar icons light while composed. */
@Composable
internal fun BehindSystemBars(background: Color) {
    val darkSurfaces = LocalDarkSurfaces.current ?: return
    val dark = !darkSystemBarIcons(background)
    DisposableEffect(darkSurfaces, dark) {
        if (dark) darkSurfaces.intValue++
        onDispose { if (dark) darkSurfaces.intValue-- }
    }
}

/** The one writer of the window's system bar appearance. */
@Composable
private fun SystemBarIcons(darkSurfaces: MutableIntState, schemeBackground: Color) {
    val view = LocalView.current
    val window = LocalContext.current.findActivity()?.window ?: return
    val dark = darkSurfaces.intValue == 0 && darkSystemBarIcons(schemeBackground)
    SideEffect {
        val bars = WindowInsetsControllerCompat(window, view)
        bars.isAppearanceLightStatusBars = dark
        bars.isAppearanceLightNavigationBars = dark
    }
}

/**
 * Entry point of the theme. [scheme] is explicit for tests and for night mode (Ember); without it
 * the user's theme setting picks Dusk (dark, the default) or Day (light).
 */
@Composable
fun GuardedSleepTheme(
    theme: Theme,
    forceDark: Boolean = false,
    scheme: AppScheme? = null,
    content: @Composable () -> Unit,
) {
    val dark =
        forceDark ||
            when (theme) {
                Theme.DARK -> true
                Theme.LIGHT -> false
                Theme.SYSTEM -> isSystemInDarkTheme()
            }
    val active = scheme ?: if (dark) AppScheme.DUSK else AppScheme.DAY
    val darkSurfaces = remember { mutableIntStateOf(0) }
    SystemBarIcons(darkSurfaces, active.colorScheme().background)
    CompositionLocalProvider(
        LocalAppColors provides active.appColors(),
        LocalSafetyColors provides SafetyColors,
        LocalDarkSurfaces provides darkSurfaces,
    ) {
        MaterialTheme(
            colorScheme = active.colorScheme(),
            typography = appTypography(),
            content = content,
        )
    }
}

private val LinkWarningScheme =
    with(SafetyColors.linkWarning) {
        DuskScheme.copy(
            primary = accent,
            onPrimary = background,
            primaryContainer = raised,
            onPrimaryContainer = text,
            secondary = muted,
            onSecondary = background,
            secondaryContainer = raised,
            onSecondaryContainer = text,
            tertiary = accent,
            onTertiary = background,
            tertiaryContainer = raised,
            onTertiaryContainer = text,
            background = background,
            onBackground = text,
            surface = background,
            onSurface = text,
            surfaceVariant = raised,
            onSurfaceVariant = muted,
            surfaceContainerLowest = background,
            surfaceContainerLow = ground,
            surfaceContainer = ground,
            surfaceContainerHigh = raised,
            surfaceContainerHighest = raised,
            outline = muted,
            outlineVariant = raised,
        )
    }

private val LinkWarningApp =
    with(SafetyColors.linkWarning) {
        DuskApp.copy(neutralChip = raised, onNeutralChip = text, secondaryText = muted)
    }

/**
 * While [active], the content takes the warning palette whatever the scheme is, night mode included
 * (`connection-status` "Level 1 tints the monitor"). The call shape never changes, so the content
 * keeps its state when the tint starts or ends.
 */
@Composable
fun LinkWarningTheme(active: Boolean, content: @Composable () -> Unit) {
    CompositionLocalProvider(
        LocalAppColors provides if (active) LinkWarningApp else LocalAppColors.current
    ) {
        MaterialTheme(
            colorScheme = if (active) LinkWarningScheme else MaterialTheme.colorScheme,
            typography = MaterialTheme.typography,
            shapes = MaterialTheme.shapes,
            content = content,
        )
    }
}
