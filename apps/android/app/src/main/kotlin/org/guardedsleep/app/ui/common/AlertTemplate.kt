package org.guardedsleep.app.ui.common

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.theme.AlertPalette

/** The big figure of an alert: shown as digits, spoken in words, never in a live region. */
data class AlertCounter(
    val text: String,
    val label: String,
    val spoken: String,
    val tag: String = "alert_counter",
)

/** Decorative stage segments plus the words that say the same (`redesign-calm-ui` design 6). */
data class AlertProgress(val active: Int, val steps: Int, val words: String)

/** The root of an alert screen: its test tag, the fixed palette and the loudest stage's band. */
data class AlertFrame(val tag: String, val palette: AlertPalette, val hazard: Boolean = false)

/** The caps label above the headline, the headline and its test tag. */
data class AlertHeadline(val label: String, val text: String, val tag: String)

/** The one sentence under the counter. */
data class AlertSentence(val text: String, val tag: String = "alert_sentence")

/** The optional figures between the headline and the body: counter, sentence, progress. */
class AlertDetails(
    val counter: AlertCounter? = null,
    val sentence: AlertSentence? = null,
    val progress: AlertProgress? = null,
)

/** The optional slots: status strip, body (the cause card), quiet buttons and the pinned action. */
class AlertSlots(
    val strip: (@Composable () -> Unit)? = null,
    val body: (@Composable ColumnScope.() -> Unit)? = null,
    val quiet: (@Composable () -> Unit)? = null,
    val action: (@Composable () -> Unit)? = null,
)

/**
 * The shared full-screen alert template (design section 6): a flat status strip hidden from
 * accessibility, a caps label, the headline, the counter with its word label, one sentence, the
 * decorative progress, a body slot (the cause card), a quiet text-button slot at the end of the
 * content and one filled action pinned below. The body scrolls; the action stays visible at 200 %
 * text. Colours come from a fixed [AlertPalette], never from the colour scheme.
 */
@Composable
fun AlertTemplate(
    frame: AlertFrame,
    headline: AlertHeadline,
    modifier: Modifier = Modifier,
    details: AlertDetails = AlertDetails(),
    slots: AlertSlots = AlertSlots(),
) {
    val palette = frame.palette
    Column(modifier.fillMaxSize().background(palette.background).testTag(frame.tag)) {
        if (frame.hazard) HazardBand()
        if (slots.strip != null) AlertStrip(palette, slots.strip)
        Column(
            Modifier.weight(1f, fill = true)
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            AlertHeading(headline, palette)
            AlertFigures(details, palette)
            if (slots.body != null) slots.body.invoke(this)
            if (slots.quiet != null) Box(Modifier.fillMaxWidth()) { slots.quiet.invoke() }
        }
        if (slots.action != null) {
            Box(
                Modifier.fillMaxWidth()
                    .padding(horizontal = 20.dp)
                    .padding(top = 8.dp, bottom = 16.dp)
            ) {
                slots.action.invoke()
            }
        }
    }
}

@Composable
private fun AlertHeading(headline: AlertHeadline, palette: AlertPalette) {
    val focus = remember { FocusRequester() }
    // Focus moves to the headline on entry; the strip and the caps label are not announced.
    LaunchedEffect(Unit) { runCatching { focus.requestFocus() } }
    Text(
        headline.label.uppercase(),
        Modifier.semantics { hideFromAccessibility() }.testTag("alert_label"),
        style = MaterialTheme.typography.labelMedium,
        color = palette.accent,
    )
    Text(
        headline.text,
        Modifier.fillMaxWidth()
            .focusRequester(focus)
            .focusable()
            .semantics {
                heading()
                // A stage change is announced once, assertively; the counter never is.
                liveRegion = LiveRegionMode.Assertive
            }
            .testTag(headline.tag),
        style = MaterialTheme.typography.headlineMedium,
        color = palette.onBackground,
    )
}

@Composable
private fun AlertFigures(details: AlertDetails, palette: AlertPalette) {
    if (details.counter != null) AlertCounterBlock(details.counter, palette)
    if (details.sentence != null) {
        Text(
            details.sentence.text,
            Modifier.testTag(details.sentence.tag),
            style = MaterialTheme.typography.bodyLarge,
            color = palette.onVariant,
        )
    }
    if (details.progress != null) ProgressLine(details.progress, palette)
}

@Composable
private fun AlertCounterBlock(counter: AlertCounter, palette: AlertPalette) {
    val bigText = LocalDensity.current.fontScale > 1.5f
    Column(
        Modifier.semantics(mergeDescendants = true) { contentDescription = counter.spoken }
            .testTag(counter.tag)
    ) {
        Text(
            counter.text,
            style =
                if (bigText) MaterialTheme.typography.headlineMedium
                else MaterialTheme.typography.displayMedium,
            color = palette.onBackground,
            fontWeight = FontWeight.SemiBold,
        )
        Text(counter.label, style = MaterialTheme.typography.bodyLarge, color = palette.onVariant)
    }
}

/** A plain sentence of an alert body, in the palette's variant colour. */
@Composable
fun AlertNote(text: String, tag: String, palette: AlertPalette) {
    Text(
        text,
        Modifier.testTag(tag),
        style = MaterialTheme.typography.bodyLarge,
        color = palette.onVariant,
    )
}

/** The status strip's content: the icon and the status headline. */
@Composable
fun AlertStripLine(palette: AlertPalette, glyph: Glyph, text: String) {
    GlyphIcon(glyph, palette.accent, size = 22.dp)
    Text(text, style = MaterialTheme.typography.titleSmall, color = palette.onBackground)
}

@Composable
private fun AlertStrip(palette: AlertPalette, content: @Composable () -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .heightIn(min = 48.dp)
            .padding(horizontal = 20.dp, vertical = 8.dp)
            .semantics { hideFromAccessibility() }
            .testTag("alert_strip"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        content()
    }
}

@Composable
private fun ProgressLine(p: AlertProgress, palette: AlertPalette) {
    Column(Modifier.testTag("alert_progress"), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(
            Modifier.fillMaxWidth().clearAndSetSemantics {},
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            repeat(p.steps) { i ->
                Box(
                    Modifier.weight(1f)
                        .height(6.dp)
                        .background(
                            if (i < p.active) palette.accent else palette.surface,
                            RoundedCornerShape(3.dp),
                        )
                )
            }
        }
        Text(p.words, style = MaterialTheme.typography.bodyMedium, color = palette.onVariant)
    }
}

/** Alternating diagonal-free hazard band along the top edge: the loudest stage. */
@Composable
private fun HazardBand() {
    Canvas(
        Modifier.fillMaxWidth()
            .height(10.dp)
            .semantics { hideFromAccessibility() }
            .testTag("alert_hazard")
    ) {
        val w = 28.dp.toPx()
        var x = 0f
        var on = true
        while (x < size.width) {
            drawRect(
                if (on) Color(0xFFFFB4AB) else Color(0xFF3A080B),
                Offset(x, 0f),
                Size(w.coerceAtMost(size.width - x), size.height),
            )
            x += w
            on = !on
        }
    }
}

/** Text, test tag and optional sub-line of the pinned action. */
data class AlertActionSpec(val text: String, val tag: String, val sub: String? = null)

/**
 * The one filled, pinned action of an alert: the palette's slab with its mandatory 2 px light
 * border (text at least 7:1).
 */
@Composable
fun AlertAction(
    spec: AlertActionSpec,
    palette: AlertPalette,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shape = RoundedCornerShape(20.dp)
    Box(
        modifier
            .fillMaxWidth()
            .heightIn(min = 72.dp)
            .background(palette.slab, shape)
            .border(2.dp, palette.slabBorder, shape)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 20.dp, vertical = 12.dp)
            .semantics { role = Role.Button }
            .testTag(spec.tag),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                spec.text,
                style = MaterialTheme.typography.titleLarge,
                color = palette.onSlab,
                textAlign = TextAlign.Center,
            )
            if (spec.sub != null) {
                Text(
                    spec.sub,
                    style = MaterialTheme.typography.bodyMedium,
                    color = palette.onSlab,
                    textAlign = TextAlign.Center,
                )
            }
        }
    }
}
