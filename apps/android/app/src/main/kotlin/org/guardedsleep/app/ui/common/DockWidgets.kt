@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.theme.LocalAppColors

/** What a dock tile shows and how it is found: icon, labels, test tag and the active state. */
data class DockTileSpec(
    val glyph: Glyph,
    val label: String,
    val accessibilityLabel: String,
    val tag: String,
    val active: Boolean = false,
    /** The consequence of a tap, one short line under the label; null for none. */
    val sub: String? = null,
)

/** A dock tile: icon above a one-line 14 sp label, at least 72 dp high. */
@Composable
fun DockTile(
    spec: DockTileSpec,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val (glyph, label, accessibilityLabel, tag, active, sub) = spec
    val scheme = MaterialTheme.colorScheme
    val container = if (active) scheme.primaryContainer else scheme.surfaceContainerHigh
    val content = if (active) scheme.onPrimaryContainer else scheme.onSurface
    Column(
        modifier
            .heightIn(min = 72.dp)
            .background(container, RoundedCornerShape(22.dp))
            .clickable(role = Role.Button, onClick = gatedFor(tag, onClick))
            .semantics { contentDescription = accessibilityLabel }
            .padding(horizontal = 4.dp, vertical = 8.dp)
            .testTag(tag),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GlyphIcon(glyph, content, size = 26.dp)
        Text(
            label,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = content,
            textAlign = TextAlign.Center,
            // From 1.5x text a long label may take a second line rather than be cut.
            maxLines = if (LocalDensity.current.fontScale >= 1.5f) 2 else 1,
            softWrap = LocalDensity.current.fontScale >= 1.5f,
            overflow = TextOverflow.Ellipsis,
        )
        if (sub != null) {
            Text(
                sub,
                style = MaterialTheme.typography.bodySmall,
                color = content,
                textAlign = TextAlign.Center,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/** The three tiles under Listen: one row, or 2 + 1 from 1.5x text so no label is cut. */
@Composable
fun DockTiles(
    modifier: Modifier = Modifier,
    content: @Composable (weighted: (Float) -> Modifier) -> Unit,
) {
    val stacked = LocalDensity.current.fontScale >= 1.5f
    if (stacked) {
        FlowRow(
            modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            maxItemsInEachRow = 2,
        ) {
            content { Modifier.weight(1f) }
        }
    } else {
        Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            content { Modifier.weight(it) }
        }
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
