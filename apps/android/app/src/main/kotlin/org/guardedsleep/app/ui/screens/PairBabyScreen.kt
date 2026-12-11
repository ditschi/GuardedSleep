package org.guardedsleep.app.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PersistableBundle
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AdaptiveButtonRow
import org.guardedsleep.app.ui.common.AmbientBar
import org.guardedsleep.app.ui.common.AmbientSpec
import org.guardedsleep.app.ui.common.BabyPermissionCards
import org.guardedsleep.app.ui.common.BabyQuiet
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.Tone
import org.guardedsleep.app.ui.common.WindowBrightness
import org.guardedsleep.app.ui.common.formatClock
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.common.rememberMicrophoneGranted
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState

/**
 * Renders the pairing payload as a QR bitmap. Inverted by default (light modules on near-black, our
 * scanner handles inversion, ADR-018) and deliberately not full white (<= 50 % brightness look).
 */
fun renderQr(payload: String, bright: Boolean): ImageBitmap? = runCatching {
    val hints =
        mapOf(
            EncodeHintType.MARGIN to 4, // quiet zone of 4 modules (ISO/IEC 18004)
            EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M,
            EncodeHintType.CHARACTER_SET to "UTF-8",
        )
    val matrix = QRCodeWriter().encode(payload, BarcodeFormat.QR_CODE, 0, 0, hints)
    val scale = (560 / matrix.width).coerceAtLeast(4)
    val fg = if (bright) 0xFFFFFFFF.toInt() else 0xFFB8B8B8.toInt()
    val bg = 0xFF080808.toInt()
    val w = matrix.width * scale
    val h = matrix.height * scale
    val px = IntArray(w * h)
    for (y in 0 until h) for (x in 0 until w) {
        px[y * w + x] = if (matrix.get(x / scale, y / scale)) fg else bg
    }
    val bmp =
        android.graphics.Bitmap.createBitmap(px, w, h, android.graphics.Bitmap.Config.ARGB_8888)
    bmp.asImageBitmap()
}
    .getOrNull()

/** What the baby pairing screen remembers: the brighter code, the copy confirmation, the text. */
@Stable
private class PairBabyUi {
    var bright by mutableStateOf(false)
    var copied by mutableStateOf(false)
    var showText by mutableStateOf(false)
}

/** The colours of the dark pairing screen: dim greys so the room stays dark. */
private object PairColors {
    val Instruction = Color(0xFFD0D0D0)
    val Quiet = Color(0xFFB0B0B0)
    val Countdown = Color(0xFFE0E0E0)
    val Expired = Color(0xFFFFB4A9)
}

/** The pairing as the screen reads it: the state, the clock and what follows from them. */
private class PairBabyView(val state: PairingState?, val now: Long) {
    val phase = state?.phase
    val payload = state?.codePayload
    val expired =
        phase == PairingPhase.EXPIRED || (state?.expiresAtElapsedMs?.let { it <= now } ?: false)
    val dimmed = expired || phase == PairingPhase.FAILED
    val showsCode =
        phase != PairingPhase.NEEDS_MICROPHONE && payload != null && phase != PairingPhase.PAIRED
}

/** S04: baby phone shows the pairing code. */
@Composable
fun PairBabyScreen(controller: AppController) {
    val state = controller.pairing.collectAsState().value
    val now by rememberElapsedNow()
    val ui = remember { PairBabyUi() }
    BackHandler { controller.cancelPairing() }
    val micGranted = rememberMicrophoneGranted()
    LaunchedEffect(micGranted, state?.phase) {
        if (micGranted && state?.phase == PairingPhase.NEEDS_MICROPHONE) controller.startPairing()
    }
    val view = PairBabyView(state, now)
    WindowBrightness(qrBrightness(ui.bright))
    BabyQuiet {
        ScreenRoot("baby_pair", background = Color(0xFF050505)) {
            ScrollColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                Title(stringResource(R.string.native_ui_pair_baby_title), "baby_pair_title")
                PairStatusBar(view.phase)
                // The permission cards before the code (`device-setup` "Baby unit permission
                // gate"): no microphone, no code; the code appears here once it is granted.
                BabyPermissionCards(tag = "baby_pair_gate")
                PairCodeArea(controller, view, ui)
                PairSafety()
                QuietButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_common_cancel),
                        "baby_pair_cancel",
                    ),
                    { controller.cancelPairing() },
                )
            }
        }
    }
}

@Composable
private fun PairStatusBar(phase: PairingPhase?) {
    val spec =
        when (phase) {
            PairingPhase.PAIRED ->
                AmbientSpec(
                    Glyph.LINK,
                    stringResource(R.string.native_ui_baby_status_connected),
                    Tone.OK,
                    "baby_pair_connected",
                )
            PairingPhase.CONNECTING ->
                AmbientSpec(
                    Glyph.REFRESH,
                    stringResource(R.string.native_ui_pair_baby_parent_found),
                    Tone.INFO,
                    "baby_pair_connecting",
                )
            PairingPhase.FAILED ->
                AmbientSpec(
                    Glyph.EXCLAIM,
                    stringResource(R.string.native_ui_pair_baby_failed),
                    Tone.BAD,
                    "baby_pair_failed",
                )
            else -> null
        }
    if (spec != null) AmbientBar(spec)
}

/** The code with its notes, or the waiting line; nothing while the microphone is missing. */
@Composable
private fun PairCodeArea(controller: AppController, view: PairBabyView, ui: PairBabyUi) {
    if (view.phase == PairingPhase.NEEDS_MICROPHONE) {
        // Nothing else: no code, no waiting line, nothing connecting.
        return
    }
    val payload = view.payload
    if (payload != null && view.showsCode) {
        PairCode(controller, view, payload, ui)
        Body(
            stringResource(R.string.native_ui_pair_baby_privacy),
            tag = "baby_pair_privacy",
            color = PairColors.Instruction,
        )
    } else if (view.phase != PairingPhase.PAIRED) {
        Body(
            stringResource(R.string.native_ui_pair_baby_waiting),
            tag = "baby_pair_waiting",
            color = PairColors.Quiet,
        )
    }
}

@Composable
private fun PairCode(
    controller: AppController,
    view: PairBabyView,
    payload: String,
    ui: PairBabyUi,
) {
    val qr = remember(payload, ui.bright) { renderQr(payload, ui.bright) }
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        if (qr != null) {
            Image(
                qr,
                contentDescription = stringResource(R.string.native_ui_pair_baby_qr_alt),
                filterQuality = FilterQuality.None,
                modifier =
                    Modifier.size(280.dp)
                        .alpha(if (view.dimmed) 0.2f else 1f)
                        .testTag("baby_pair_qr"),
            )
        }
    }
    if (view.dimmed) {
        ExpiredCode(controller, ui)
    } else {
        CodeInstruction(view)
        CodeTools(payload, ui)
    }
}

@Composable
private fun ExpiredCode(controller: AppController, ui: PairBabyUi) {
    Body(
        stringResource(R.string.native_ui_pair_baby_expired),
        tag = "baby_pair_expired",
        color = PairColors.Expired,
    )
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_pair_baby_new_code), "baby_pair_new_code"),
        {
            ui.copied = false
            controller.refreshPairingCode()
        },
    )
}

@Composable
private fun CodeInstruction(view: PairBabyView) {
    Body(
        stringResource(R.string.native_ui_pair_baby_instruction),
        tag = "baby_pair_instruction",
        color = PairColors.Instruction,
    )
    val remaining = (view.state?.expiresAtElapsedMs ?: view.now) - view.now
    Text(
        stringResource(R.string.native_ui_pair_baby_valid_for, formatClock(remaining)),
        Modifier.testTag("baby_pair_countdown"),
        style = MaterialTheme.typography.titleLarge,
        color = PairColors.Countdown,
    )
    if (view.phase == PairingPhase.SHOWING_CODE) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(Glyph.REFRESH, PairColors.Quiet, size = 20.dp)
            Body(
                stringResource(R.string.native_ui_pair_baby_waiting),
                tag = "baby_pair_waiting",
                color = PairColors.Quiet,
            )
        }
    }
}

/** The text form contains the secret: only on request, never saved or logged. */
@Composable
private fun CodeTools(payload: String, ui: PairBabyUi) {
    val ctx = LocalContext.current
    if (ui.showText) {
        Text(
            payload,
            Modifier.fillMaxWidth()
                .background(Color(0xFF151515), RoundedCornerShape(12.dp))
                .padding(12.dp)
                .testTag("baby_pair_code_text"),
            style = MaterialTheme.typography.bodySmall,
            fontFamily = FontFamily.Monospace,
            color = PairColors.Quiet,
            maxLines = 3,
            overflow = TextOverflow.Ellipsis,
        )
    }
    AdaptiveButtonRow {
        SecondaryButton(
            ControlLabel(
                stringResource(
                    if (ui.copied) R.string.native_ui_pair_baby_copied
                    else R.string.native_ui_pair_baby_copy
                ),
                "baby_pair_copy",
            ),
            {
                copyCode(ctx, payload)
                ui.copied = true
            },
        )
        SecondaryButton(
            ControlLabel(
                stringResource(
                    if (ui.showText) R.string.native_ui_pair_baby_hide_text
                    else R.string.native_ui_pair_baby_show_text
                ),
                "baby_pair_show_text",
            ),
            { ui.showText = !ui.showText },
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_pair_baby_brighter),
                "baby_pair_brighter",
            ),
            { ui.bright = !ui.bright },
        )
    }
}

/** Battery safety advice for the baby unit (`device-setup` "Battery safety copy"). */
@Composable
private fun PairSafety() {
    Column(
        Modifier.fillMaxWidth().testTag("baby_pair_safety"),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Body(stringResource(R.string.native_ui_setup_safety_body), color = PairColors.Quiet)
        Body(stringResource(R.string.native_ui_setup_charging_tip), color = PairColors.Instruction)
    }
}

/**
 * The code is a secret: mark the clip sensitive so Android hides it in the clipboard preview, and
 * clear it after [CLIP_CLEAR_MS] (best effort: the timer dies with the process).
 */
private fun copyCode(ctx: Context, payload: String) {
    val cm = ctx.getSystemService(ClipboardManager::class.java) ?: return
    val clip = ClipData.newPlainText(CLIP_LABEL, payload)
    clip.description.extras =
        PersistableBundle().apply { putBoolean("android.content.extra.IS_SENSITIVE", true) }
    cm.setPrimaryClip(clip)
    Handler(Looper.getMainLooper()).postDelayed({ clearPairingClip(cm) }, CLIP_CLEAR_MS)
}

internal const val CLIP_LABEL = "guardedsleep-pairing-code"
internal const val CLIP_CLEAR_MS = 60_000L

/** Clears the clipboard only when the clip on it is still the one [copyCode] put there. */
internal fun clearPairingClip(cm: ClipboardManager) {
    if (cm.primaryClipDescription?.label != CLIP_LABEL) return
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) cm.clearPrimaryClip()
    else cm.setPrimaryClip(ClipData.newPlainText("", ""))
}

/** QR window brightness: no override by default (the system or auto value), 0.9 on request. */
internal fun qrBrightness(bright: Boolean): Float? = if (bright) 0.9f else null
