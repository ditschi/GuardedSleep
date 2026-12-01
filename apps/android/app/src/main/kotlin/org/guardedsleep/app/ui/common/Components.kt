@file:OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.theme.LocalAppColors

/** Inside [AdaptiveButtonRow] labels stay on one line (no mid-word wrapping). */
val LocalSingleLine = androidx.compose.runtime.compositionLocalOf { false }

/**
 * Equal-width buttons side by side when every label fits on one line, otherwise stacked full width.
 * Children must be plain buttons (one layout node each).
 */
@Composable
fun AdaptiveButtonRow(
    modifier: Modifier = Modifier,
    gap: Dp = 8.dp,
    content: @Composable () -> Unit,
) {
    androidx.compose.ui.layout.Layout(
        content = {
            androidx.compose.runtime.CompositionLocalProvider(
                LocalSingleLine provides true,
                content,
            )
        },
        modifier = modifier.fillMaxWidth(),
    ) { measurables, constraints ->
        val g = gap.roundToPx()
        val n = measurables.size
        val natural = measurables.maxOfOrNull { it.maxIntrinsicWidth(Int.MAX_VALUE) } ?: 0
        val sideBySide = n * natural + g * (n - 1) <= constraints.maxWidth
        val w = constraints.maxWidth
        if (sideBySide) {
            val cw = (w - g * (n - 1)) / n
            val ps = measurables.map {
                it.measure(androidx.compose.ui.unit.Constraints.fixedWidth(cw))
            }
            val h = ps.maxOfOrNull { it.height } ?: 0
            layout(w, h) { ps.forEachIndexed { i, p -> p.placeRelative(i * (cw + g), 0) } }
        } else {
            val ps = measurables.map {
                it.measure(androidx.compose.ui.unit.Constraints.fixedWidth(w))
            }
            val h = ps.sumOf { it.height } + g * (n - 1).coerceAtLeast(0)
            layout(w, h) {
                var y = 0
                ps.forEach { p ->
                    p.placeRelative(0, y)
                    y += p.height + g
                }
            }
        }
    }
}

val MinTouch = 48.dp
val PrimaryHeight = 72.dp
val Gutter = 16.dp

/**
 * Screen root: safe-drawing insets, background, test tags exposed as resource ids
 * (Maestro/UiAutomator).
 */
@Composable
fun ScreenRoot(
    tag: String,
    modifier: Modifier = Modifier,
    background: Color = MaterialTheme.colorScheme.background,
    content: @Composable androidx.compose.foundation.layout.BoxScope.() -> Unit,
) {
    Box(
        modifier
            .fillMaxSize()
            .background(background)
            .safeDrawingPadding()
            .semantics { testTagsAsResourceId = true }
            .testTag(tag)
    ) {
        content()
    }
}

@Composable
fun ScrollColumn(
    modifier: Modifier = Modifier,
    verticalArrangement: Arrangement.Vertical = Arrangement.spacedBy(12.dp),
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = Gutter, vertical = Gutter),
        verticalArrangement = verticalArrangement,
        content = content,
    )
}

@Composable
fun Title(text: String, tag: String, modifier: Modifier = Modifier) {
    Text(
        text,
        modifier.semantics { heading() }.testTag(tag),
        style = MaterialTheme.typography.headlineMedium,
        fontWeight = FontWeight.SemiBold,
        color = MaterialTheme.colorScheme.onBackground,
    )
}

@Composable
fun Body(
    text: String,
    modifier: Modifier = Modifier,
    tag: String? = null,
    color: Color = LocalAppColors.current.secondaryText,
) {
    Text(
        text,
        (if (tag != null) modifier.testTag(tag) else modifier),
        style = MaterialTheme.typography.bodyLarge,
        color = color,
    )
}

@Composable
fun AppCard(
    modifier: Modifier = Modifier,
    container: Color = MaterialTheme.colorScheme.surfaceVariant,
    onClick: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val m = modifier.fillMaxWidth()
    Surface(
        modifier = if (onClick != null) m.clickable(role = Role.Button, onClick = onClick) else m,
        shape = RoundedCornerShape(20.dp),
        color = container,
    ) {
        Column(
            Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
            content = content,
        )
    }
}

/** Setup/permission row state (S02/S03). */
enum class RowState {
    DONE,
    TODO,
    BLOCKED,
    CHECKING,
}

@Composable
fun RowScope.Spacer8() {
    Spacer(Modifier.size(8.dp))
}

fun Modifier.minWidth(w: Dp): Modifier = widthIn(min = w)

@Composable
fun Dot(color: Color, size: Dp = 10.dp) {
    Box(Modifier.size(size).background(color, RoundedCornerShape(50)))
}
