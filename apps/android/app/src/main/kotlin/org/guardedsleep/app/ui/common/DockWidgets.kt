package org.guardedsleep.app.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.theme.LocalAppColors

/** How Quiet looks right now; the words and the colours say it together. */
data class QuietBarSpec(
    /** Until when Quiet runs, already formatted; null while it is off. */
    val until: String?,
    /** A noise alert is shown: Quiet is what the parent reaches for, so it is filled. */
    val urgent: Boolean,
)

/** Quiet as a full-width bar under Listen and Talk; its place never changes. */
@Composable
fun QuietBar(spec: QuietBarSpec, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    val name = stringResource(R.string.native_ui_pause_chip)
    val label = spec.until?.let { stringResource(R.string.native_ui_pause_quiet_until, it) } ?: name
    val (container, content) =
        when {
            spec.until != null -> scheme.primaryContainer to scheme.onPrimaryContainer
            spec.urgent -> scheme.primary to scheme.onPrimary
            else -> scheme.surfaceContainerHigh to scheme.onSurface
        }
    Row(
        modifier
            .fillMaxWidth()
            .heightIn(min = 72.dp)
            .background(container, RoundedCornerShape(22.dp))
            .clickable(role = Role.Button, onClick = gatedFor("alert_pause_button", onClick))
            .semantics(mergeDescendants = true) { contentDescription = label }
            .padding(horizontal = 16.dp, vertical = 10.dp)
            .testTag("alert_pause_button"),
        horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphIcon(Glyph.PAUSE, content, size = 24.dp)
        Text(
            label,
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.Bold,
            color = content,
        )
    }
}

/** The quiet line under the strip: Quiet mode and the last test. */
@Composable
fun MetaLine(text: String, onClick: (() -> Unit)?, modifier: Modifier = Modifier) {
    val base = modifier.fillMaxWidth().heightIn(min = 32.dp)
    Text(
        text,
        (if (onClick != null) base.clickable(role = Role.Button, onClick = gated(onClick))
            else base)
            .testTag("parent_meta"),
        style = MaterialTheme.typography.bodyMedium,
        color = LocalAppColors.current.secondaryText,
    )
}
