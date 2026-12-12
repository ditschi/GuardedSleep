package org.guardedsleep.app.ui.common

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R

/*
 * Sheets and dialogs are drawn inside the screen (no separate window) so they are part of the
 * semantics tree, work with screenshot tests and can be dismissed with Back.
 */

@Composable
fun SheetOverlay(
    tag: String,
    title: String,
    onDismiss: () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    BackHandler(onBack = onDismiss)
    val windowHeight = LocalWindowInfo.current.containerSize.height
    val maxH = with(LocalDensity.current) { (windowHeight * 0.85f).toDp() }
    Box(Modifier.fillMaxSize()) {
        Box(
            Modifier.fillMaxSize()
                .background(Color(0xAA000000))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = gated(onDismiss),
                )
        )
        Surface(
            Modifier.align(Alignment.BottomCenter)
                .fillMaxWidth()
                .heightIn(max = maxH)
                .semantics { paneTitle = title }
                .testTag(tag),
            shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp),
            color = MaterialTheme.colorScheme.surface,
        ) {
            Column(
                Modifier.verticalScroll(rememberScrollState()).padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                // A visible Close next to the title: back and the scrim are not discoverable for
                // everyone (`ui-appearance` "Back behaviour while monitoring").
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        title,
                        Modifier.weight(1f),
                        style = MaterialTheme.typography.titleLarge,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    QuietButton(
                        ControlLabel(
                            stringResource(R.string.native_ui_common_close),
                            "sheet_close",
                        ),
                        onDismiss,
                    )
                }
                content()
            }
        }
    }
}

/** The texts, test tags and weight of a [ConfirmDialog]. */
data class ConfirmSpec(
    val tag: String,
    val title: String,
    val body: String,
    val confirmText: String,
    val cancelText: String,
    val confirmTag: String,
    val cancelTag: String,
    val destructive: Boolean = true,
    /** A second paragraph under the body, tagged "<tag>_note"; null shows none. */
    val note: String? = null,
)

@Composable
fun ConfirmDialog(spec: ConfirmSpec, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    val (tag, title, body, confirmText, cancelText, confirmTag, cancelTag, destructive) = spec
    DialogFrame(tag, title, onDismiss) {
        Body(body)
        spec.note?.let { Body(it, tag = "${tag}_note") }
        // Safe choice first and largest; the destructive one is smaller and apart.
        PrimaryButton(ControlLabel(cancelText, cancelTag), onDismiss)
        SecondaryButton(
            ControlLabel(confirmText, confirmTag),
            onConfirm,
            modifier = Modifier.fillMaxWidth(),
            destructive = destructive,
        )
    }
}

/**
 * A centred dialog card with a title over a scrim that dismisses it; [content] follows the title.
 */
@Composable
fun DialogFrame(
    tag: String,
    title: String,
    onDismiss: () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    BackHandler(onBack = onDismiss)
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
        Box(
            Modifier.fillMaxSize()
                .background(Color(0xAA000000))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = gated(onDismiss),
                )
        )
        Surface(
            Modifier.padding(24.dp)
                .widthIn(max = 420.dp)
                .semantics { paneTitle = title }
                .testTag(tag),
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.surface,
        ) {
            Column(Modifier.padding(24.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(
                    title,
                    Modifier.testTag("${tag}_title"),
                    style = MaterialTheme.typography.titleLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                content()
            }
        }
    }
}

/** The test tags of a [StopMonitoringDialog]: "Stop" itself, or "Wrong connection?". */
enum class StopDialogKind(val tag: String, val confirmTag: String, val cancelTag: String) {
    STOP("dialog_stop", "dialog_stop_confirm", "dialog_stop_cancel"),
    CHOOSE_OTHER(
        "dialog_choose_other",
        "dialog_choose_other_confirm",
        "dialog_choose_other_cancel",
    ),
}

/**
 * The stop confirmation of `device-setup` "Stopping monitoring on the parent": one dialog for the
 * More sheet, the quiet Stop button and "Wrong connection?" of the alert screens. Opening or
 * cancelling it does nothing else: it silences and acknowledges no alert, so a running alarm keeps
 * sounding underneath. Two equal-weight outlined buttons, "Keep monitoring" neutral and "Stop
 * monitoring" in the theme error colour, side by side or stacked at equal width; nothing is focused
 * at first.
 */
@Composable
fun StopMonitoringDialog(
    name: String?,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    kind: StopDialogKind = StopDialogKind.STOP,
) {
    val title =
        if (name != null) stringResource(R.string.native_ui_stop_title_named, name)
        else stringResource(R.string.native_ui_stop_title)
    val body =
        if (name != null) stringResource(R.string.native_ui_stop_parent_body, name)
        else stringResource(R.string.native_ui_stop_parent_body_default)
    DialogFrame(kind.tag, title, onDismiss) {
        Body(body)
        EqualButtons {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_stop_cancel), kind.cancelTag),
                onDismiss,
            )
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_stop_confirm), kind.confirmTag),
                onConfirm,
                destructive = true,
            )
        }
    }
}

/**
 * Two buttons of the same width and height: side by side when each one-line label fits in half the
 * row, else stacked at full width (large font scales).
 */
@Composable
fun EqualButtons(content: @Composable () -> Unit) {
    Layout(content, Modifier.fillMaxWidth()) { measurables, constraints ->
        val gap = 12.dp.roundToPx()
        val width = constraints.maxWidth
        val half = (width - gap) / 2
        val sideBySide = measurables.all { it.maxIntrinsicWidth(Constraints.Infinity) <= half }
        val each = if (sideBySide) half else width
        // Intrinsics, not a first measure(): a Measurable may be measured once per pass.
        val height = measurables.maxOf { it.minIntrinsicHeight(each) }
        val placed = measurables.map { it.measure(Constraints.fixed(each, height)) }
        val total = if (sideBySide) height else height * placed.size + gap * (placed.size - 1)
        layout(width, total) {
            placed.forEachIndexed { i, p ->
                if (sideBySide) p.place(i * (each + gap), 0) else p.place(0, i * (height + gap))
            }
        }
    }
}
