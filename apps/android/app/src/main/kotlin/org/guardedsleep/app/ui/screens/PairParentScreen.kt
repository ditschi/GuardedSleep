package org.guardedsleep.app.ui.screens

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.util.Size
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import java.util.concurrent.Executors
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SystemSettings
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.theme.LocalAppColors
import org.guardedsleep.app.ui.theme.StateColors
import zxingcpp.BarcodeReader

/** Camera preview + QR analyzer; replaced by a placeholder in screenshot tests. */
val LocalScannerView =
    staticCompositionLocalOf<@Composable (onCode: (String) -> Unit, modifier: Modifier) -> Unit> {
        { onCode, modifier -> CameraScanner(onCode, modifier) }
    }

/** S05: parent phone scans the code (or pastes it). */
@Composable
fun PairParentScreen(controller: AppController) {
    val ctx = LocalContext.current
    val env = LocalUiEnv.current
    val state = controller.pairing.collectAsState().value
    var refresh by remember { mutableIntStateOf(0) }
    LifecycleResumeEffect(Unit) {
        refresh++
        onPauseOrDispose {}
    }
    val granted =
        env.cameraGranted
            ?: remember(refresh) {
                ContextCompat.checkSelfPermission(ctx, Manifest.permission.CAMERA) ==
                    PackageManager.PERMISSION_GRANTED
            }
    var denials by remember { mutableIntStateOf(0) }
    // "Try again" is offered three times; then only a new code or invite helps.
    var retries by remember { mutableIntStateOf(0) }
    val launcher =
        rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
            refresh++
            if (!ok) denials++
        }
    // The pasted code is a secret: plain remember, never saved instance state.
    var pasted by remember { mutableStateOf("") }
    AskCameraOnce(granted || env.cameraGranted != null) {
        launcher.launch(Manifest.permission.CAMERA)
    }
    BackHandler { controller.cancelPairing() }
    ParentPairContent(
        PairParentView(
            state?.phase ?: PairingPhase.SCANNING,
            state?.error,
            granted,
            state?.checkCode?.let(::ShownCheckCode),
            retriesLeft = retries < MAX_RETRIES,
        ),
        PasteField(pasted, { pasted = it }, remember { FocusRequester() }),
        PairParentActions(
            onCode = { controller.submitPairingCode(it) },
            onSubmitPaste = { controller.submitPairingCode(pasted.trim()) },
            onAllowCamera = {
                if (cameraNeedsSettings(ctx, denials)) {
                    SystemSettings.launch(ctx, SystemSettings.appDetails(ctx))
                } else {
                    launcher.launch(Manifest.permission.CAMERA)
                }
            },
            onRetry = {
                retries++
                controller.startPairing()
            },
            onCancel = { controller.cancelPairing() },
        ),
    )
}

/** After refusals, a camera dialog that no longer shows needs the app's settings instead. */
private fun cameraNeedsSettings(ctx: Context, denials: Int): Boolean {
    val activity = ctx.findActivity() ?: return false
    return denials > 0 && !activity.shouldShowRequestPermissionRationale(Manifest.permission.CAMERA)
}

/** Asks for the camera once, on first show, unless a test fixed the answer. */
@Composable
private fun AskCameraOnce(skip: Boolean, ask: () -> Unit) {
    var askedOnce by remember { mutableStateOf(false) }
    if (skip || askedOnce) return
    askedOnce = true
    DisposableEffect(Unit) {
        ask()
        onDispose {}
    }
}

/** What the pairing shows: the phase, the error and whether the camera is allowed. */
class PairParentView(
    val phase: PairingPhase,
    val error: PairingError?,
    val cameraGranted: Boolean,
    /** The joining device's check code, shown from the scan on. */
    val checkCode: ShownCheckCode? = null,
    /** False after the third "Try again": the screen then asks for a new code or invite. */
    val retriesLeft: Boolean = true,
)

private const val MAX_RETRIES = 3

/** The 4 digits of a check code, as the joining device shows them. */
@JvmInline value class ShownCheckCode(val digits: String)

/** The pasted code and the field that holds it. */
class PasteField(val text: String, val onChange: (String) -> Unit, val focus: FocusRequester)

/** What the pairing screen's controls do. */
class PairParentActions(
    val onCode: (String) -> Unit,
    val onSubmitPaste: () -> Unit,
    val onAllowCamera: () -> Unit,
    val onRetry: () -> Unit,
    val onCancel: () -> Unit,
)

@Composable
fun ParentPairContent(view: PairParentView, paste: PasteField, actions: PairParentActions) {
    val connecting = view.phase == PairingPhase.CONNECTING
    val cameraDenied = !view.cameraGranted || view.error == PairingError.CAMERA_DENIED
    ScreenRoot("parent_pair") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Title(stringResource(R.string.native_ui_pair_parent_title), "parent_pair_title")
            Body(
                stringResource(R.string.native_ui_pair_parent_camera_why),
                tag = "parent_pair_camera_why",
            )
            if (cameraDenied) CameraDeniedCard(actions.onAllowCamera, paste.focus)
            else ScannerBox(actions.onCode)
            if (view.checkCode != null) CheckCodeCard(view.checkCode.digits)
            if (connecting) ConnectingRow()
            if (view.error != null && view.error != PairingError.CAMERA_DENIED) {
                ErrorBlock(view.error, view.retriesLeft, actions.onRetry, actions.onCancel)
            }
            if (!connecting) PasteSection(paste, actions.onSubmitPaste)
            QuietButton(
                ControlLabel(
                    stringResource(R.string.native_ui_common_cancel),
                    "parent_pair_cancel",
                ),
                actions.onCancel,
            )
        }
    }
}

@Composable
private fun CameraDeniedCard(onAllowCamera: () -> Unit, focus: FocusRequester) {
    Column(
        Modifier.fillMaxWidth()
            .background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(20.dp))
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(Glyph.CROSS, LocalAppColors.current.bad)
            Text(
                stringResource(R.string.native_ui_pair_error_camera_denied),
                Modifier.testTag("parent_pair_camera_denied"),
                style = MaterialTheme.typography.titleMedium,
                color = MaterialTheme.colorScheme.onSurface,
            )
        }
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_pair_error_allow_camera),
                "parent_pair_allow_camera",
            ),
            onAllowCamera,
            modifier = Modifier.fillMaxWidth(),
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_pair_error_paste_instead),
                "parent_pair_paste_instead",
            ),
            { runCatching { focus.requestFocus() } },
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun ScannerBox(onCode: (String) -> Unit) {
    Box(
        Modifier.fillMaxWidth()
            .widthIn(max = 420.dp)
            .aspectRatio(1f)
            .clip(RoundedCornerShape(20.dp))
            .background(Color.Black)
            .testTag("parent_pair_scanner")
    ) {
        LocalScannerView.current(onCode, Modifier.matchParentSize())
    }
}

@Composable
private fun ConnectingRow() {
    Row(
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (LocalUiEnv.current.reduceMotion) {
            GlyphIcon(Glyph.REFRESH, MaterialTheme.colorScheme.primary)
        } else {
            CircularProgressIndicator(
                Modifier.padding(2.dp).heightIn(max = 24.dp),
                strokeWidth = 2.dp,
            )
        }
        Text(
            stringResource(R.string.native_ui_pair_parent_connecting),
            Modifier.testTag("parent_pair_connecting"),
            style = MaterialTheme.typography.titleMedium,
            color = MaterialTheme.colorScheme.onBackground,
        )
    }
}

@Composable
private fun PasteSection(paste: PasteField, onSubmit: () -> Unit) {
    OutlinedTextField(
        value = paste.text,
        onValueChange = paste.onChange,
        label = { Text(stringResource(R.string.native_ui_pair_parent_paste_label)) },
        modifier =
            Modifier.fillMaxWidth().focusRequester(paste.focus).testTag("parent_pair_paste_field"),
        maxLines = 4,
        keyboardOptions =
            KeyboardOptions(
                capitalization = KeyboardCapitalization.None,
                autoCorrectEnabled = false,
            ),
    )
    PrimaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_pair_parent_paste_submit),
            "parent_pair_paste_submit",
        ),
        onSubmit,
        enabled = paste.text.isNotBlank(),
    )
}

@Composable
private fun ErrorBlock(
    error: PairingError,
    retriesLeft: Boolean,
    onRetry: () -> Unit,
    onDone: () -> Unit,
) {
    val text =
        when (error) {
            PairingError.NOT_OUR_CODE -> R.string.native_ui_pair_error_not_ours
            PairingError.EXPIRED -> R.string.native_ui_pair_error_expired
            PairingError.KEY_MISMATCH -> R.string.native_ui_pair_error_mismatch
            PairingError.ALREADY_PAIRED -> R.string.native_ui_pair_error_already_paired
            PairingError.UNREACHABLE -> R.string.native_ui_pair_error_unreachable
            PairingError.INCOMPLETE_PASTE -> R.string.native_ui_pair_error_incomplete
            PairingError.CAMERA_DENIED -> R.string.native_ui_pair_error_camera_denied
            PairingError.NOT_ACCEPTED -> R.string.native_ui_pair_error_not_accepted
        }
    Column(
        Modifier.fillMaxWidth()
            .background(StateColors.Red, RoundedCornerShape(16.dp))
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.Top,
        ) {
            GlyphIcon(Glyph.EXCLAIM, StateColors.OnState)
            Text(
                stringResource(text),
                Modifier.testTag("parent_pair_error").weight(1f),
                style = MaterialTheme.typography.titleMedium,
                color = StateColors.OnState,
            )
        }
        ErrorActions(error, retriesLeft, onRetry, onDone)
    }
}

@Composable
private fun ErrorActions(
    error: PairingError,
    retriesLeft: Boolean,
    onRetry: () -> Unit,
    onDone: () -> Unit,
) {
    if (error == PairingError.NOT_ACCEPTED) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_common_ok),
                "parent_pair_not_accepted_ok",
            ),
            onDone,
            modifier = Modifier.fillMaxWidth(),
        )
    }
    if (error == PairingError.UNREACHABLE && !retriesLeft) {
        Body(
            stringResource(R.string.native_ui_pair_error_retries_used),
            tag = "parent_pair_retries_used",
        )
    } else if (error == PairingError.UNREACHABLE) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_common_try_again),
                "parent_pair_retry",
            ),
            onRetry,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

/** The 4-digit code the people in the room compare with the inviter's screen. */
@Composable
private fun CheckCodeCard(code: String) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(
            stringResource(R.string.native_ui_pair_parent_check_code, code),
            Modifier.testTag("parent_pair_check_code"),
            style = MaterialTheme.typography.headlineMedium,
        )
        Body(
            stringResource(R.string.native_ui_pair_parent_check_code_hint),
            tag = "parent_pair_check_code_hint",
        )
    }
}

/** 1280 x 720 frames, only the latest one analysed. */
private fun qrImageAnalysis(): ImageAnalysis =
    ImageAnalysis.Builder()
        .setResolutionSelector(
            ResolutionSelector.Builder()
                .setResolutionStrategy(
                    ResolutionStrategy(
                        Size(1280, 720),
                        ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER,
                    )
                )
                .build()
        )
        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
        .build()

/** The same code is passed on once, and again only after three seconds. */
private class ScanDebounce {
    private var lastText: String? = null
    private var lastAt = 0L

    fun accept(text: String, now: Long): Boolean {
        if (text == lastText && now - lastAt <= 3000) return false
        lastText = text
        lastAt = now
        return true
    }
}

@Composable
private fun CameraScanner(onCode: (String) -> Unit, modifier: Modifier) {
    val ctx = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val onCodeState = rememberUpdatedState(onCode)
    val previewView = remember {
        PreviewView(ctx).apply { scaleType = PreviewView.ScaleType.FILL_CENTER }
    }
    DisposableEffect(lifecycleOwner) {
        val analysisExecutor = Executors.newSingleThreadExecutor()
        val future = ProcessCameraProvider.getInstance(ctx)
        val main = ContextCompat.getMainExecutor(ctx)
        val reader =
            BarcodeReader(
                BarcodeReader.Options(
                    formats = setOf(BarcodeReader.Format.QR_CODE),
                    tryInvert = true,
                    tryHarder = true,
                )
            )
        val debounce = ScanDebounce()
        val handler = Handler(Looper.getMainLooper())
        val analysis = qrImageAnalysis()
        analysis.setAnalyzer(analysisExecutor) { image ->
            try {
                val text = reader.read(image).firstOrNull()?.text
                if (text != null && debounce.accept(text, System.currentTimeMillis())) {
                    handler.post { onCodeState.value(text) }
                }
            } finally {
                image.close()
            }
        }
        var provider: ProcessCameraProvider? = null
        future.addListener(
            {
                provider = future.get()
                val preview =
                    Preview.Builder().build().also {
                        it.setSurfaceProvider(previewView.surfaceProvider)
                    }
                runCatching {
                    provider?.unbindAll()
                    provider?.bindToLifecycle(
                        lifecycleOwner,
                        CameraSelector.DEFAULT_BACK_CAMERA,
                        preview,
                        analysis,
                    )
                }
            },
            main,
        )
        onDispose {
            analysis.clearAnalyzer()
            provider?.unbindAll()
            analysisExecutor.shutdown()
        }
    }
    AndroidView(factory = { previewView }, modifier = modifier)
}
