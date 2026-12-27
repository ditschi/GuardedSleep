package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.colorResource
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.R as AppR
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.RenameDialog
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.connectionCap
import org.guardedsleep.app.ui.theme.LocalAppColors

/**
 * S01: the first start only, with no pairing in either role. Two large choices (120 dp each) and
 * the settings gear; the start mode is not set here but in Settings › Open at start.
 */
@Composable
fun RoleScreen(controller: AppController, onSettings: () -> Unit = {}) {
    val settingsLabel = stringResource(R.string.native_ui_common_settings)
    ScreenRoot("role") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            // The gear is the only way to the own relay, TURN and the only-local switch before
            // the first pairing (`device-setup` "Role choice").
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                BrandMark()
                Text(
                    stringResource(R.string.native_ui_common_app_name),
                    Modifier.testTag("brand_name"),
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Title(
                    stringResource(R.string.native_ui_role_title),
                    "role_title",
                    Modifier.weight(1f),
                )
                GlyphButton(GlyphLabel(Glyph.GEAR, settingsLabel, "settings_gear"), onSettings)
            }
            RoleCard(
                RoleCardSpec(
                    "role_baby",
                    Glyph.MIC,
                    R.string.native_ui_role_baby_title,
                    R.string.native_ui_role_baby_hint,
                )
            ) {
                controller.chooseRole(Role.BABY)
            }
            RoleCard(
                RoleCardSpec(
                    "role_parent",
                    Glyph.BELL,
                    R.string.native_ui_role_parent_title,
                    R.string.native_ui_role_parent_hint,
                )
            ) {
                controller.chooseRole(Role.PARENT)
            }
            Body(stringResource(R.string.native_ui_role_order_hint), tag = "role_order_hint")
            PrivacyLine("role_privacy_note")
        }
    }
}

/**
 * The app's mark at 28 dp next to its name (`ui-appearance` "Brand mark"): the launcher foreground
 * on the launcher background, so it cannot drift from the icon. The layer is the 108 dp adaptive
 * canvas, of which 72 dp are visible, hence 42 dp. Decorative.
 */
@Composable
private fun BrandMark(modifier: Modifier = Modifier) {
    Box(
        modifier
            .size(28.dp)
            .clip(RoundedCornerShape(7.dp))
            .background(colorResource(AppR.color.ic_launcher_background))
            .testTag("brand_mark"),
        contentAlignment = Alignment.Center,
    ) {
        Image(
            painterResource(AppR.drawable.ic_launcher_foreground),
            contentDescription = null,
            Modifier.requiredSize(42.dp),
        )
    }
}

/** The privacy promise: encrypted between the devices, no account, no cloud recording. */
@Composable
internal fun PrivacyLine(tag: String) {
    Row(
        Modifier.fillMaxWidth().testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        GlyphIcon(Glyph.SHIELD, LocalAppColors.current.secondaryText, size = 20.dp)
        Body(stringResource(R.string.native_ui_home_privacy))
    }
}

/** What a role card shows: the test tag, the glyph, the title and the hint. */
private class RoleCardSpec(
    val tag: String,
    val glyph: Glyph,
    @StringRes val title: Int,
    @StringRes val hint: Int,
)

@Composable
private fun RoleCard(spec: RoleCardSpec, onClick: () -> Unit) {
    AppCard(Modifier.testTag(spec.tag).heightIn(min = 120.dp), onClick = onClick) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 88.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(spec.glyph, MaterialTheme.colorScheme.primary, size = 40.dp)
            Column(Modifier.weight(1f)) {
                Text(
                    stringResource(spec.title),
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Body(stringResource(spec.hint), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

private fun AppState.entersParentScan(autoScanned: Boolean) =
    role == Role.PARENT && parentConnections.isEmpty() && !autoScanned

/**
 * S06: one Home with one card per role, always both (`device-setup` "Role cards"). A row starts its
 * connection, the add button pairs a new device. With two paired roles a star on each header marks
 * the favourite role, which comes first. The start mode and the automatic start live in Settings ›
 * Open at start, reached from the gear.
 */
@Composable
fun HomeScreen(
    controller: AppController,
    onSettings: () -> Unit,
    /** True once the parent's empty home opened the scan screen for this entry. */
    autoScanned: Boolean = true,
    onAutoScanned: () -> Unit = {},
) {
    val app = controller.app.collectAsState().value
    val settings = controller.settings.collectAsState().value
    // `device-setup`, "Parent pairing entry": with no parent pairing saved, the parent role goes
    // straight to the scan screen, once. Cancelling lands here again; the flag keeps it from
    // reopening.
    LaunchedEffect(app.role, app.parentConnections.isEmpty(), autoScanned) {
        if (app.entersParentScan(autoScanned)) {
            onAutoScanned()
            controller.startPairing()
        }
    }
    val settingsLabel = stringResource(R.string.native_ui_common_settings)
    val dialogs = remember { RowDialogs() }
    ScreenRoot("home") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                BrandMark(Modifier.padding(end = 8.dp))
                Box(Modifier.weight(1f).testTag("brand_name")) {
                    Title(stringResource(R.string.native_ui_common_app_name), "home_title")
                }
                // The gear sits in the header; the whole 48 dp square is the target.
                GlyphButton(GlyphLabel(Glyph.GEAR, settingsLabel, "settings_gear"), onSettings)
            }
            val cards = homeRoleOrder(app)
            cards.forEach { role ->
                HomeRoleCard(
                    controller,
                    HomeRoleSpec(
                        role,
                        app.connectionsOf(role),
                        cap = app.connectionCap(role),
                        riskyDefault =
                            role == Role.PARENT &&
                                controller.alertSettingRisky(settings.defaultAlertSetting),
                        micNeeded = role == Role.BABY && app.microphoneNeeded,
                        starred = app.pairedRoles.size == Role.entries.size,
                        isDefault = app.defaultRole == role,
                    ),
                    dialogs,
                )
            }
            // Once, after the last card, and only while a connection exists.
            if (app.pairedRoles.isNotEmpty()) LostDeviceEnd(dialogs)
            PrivacyLine("home_privacy")
        }
        // The sheet first: the forget confirmation it opens must be drawn above it.
        CapSheetHost(controller, dialogs)
        HomeDialogs(controller, dialogs)
    }
}

/**
 * The cards in order: paired roles before unpaired ones, and with both paired the default role
 * first (the parent when none is set).
 */
private fun homeRoleOrder(app: AppState): List<Role> {
    val first = app.defaultRole ?: Role.PARENT
    val byDefault = listOf(first) + Role.entries.filter { it != first }
    return byDefault.filter { it in app.pairedRoles } + byDefault.filter { it !in app.pairedRoles }
}

/** The dialogs of Home: rename and forget act on the connection's own role. */
@Composable
internal fun HomeDialogs(controller: AppController, dialogs: RowDialogs) {
    val app = controller.app.collectAsState().value
    val view = LocalView.current
    dialogs.renaming?.let { ref ->
        val list = app.connectionsOf(ref.role)
        val c = list.firstOrNull { it.id == ref.id }
        RenameDialog(
            initial = c?.let { connectionLabel(it, list, ref.role) }.orEmpty(),
            onSave = { controller.renameConnection(ref.role, ref.id, it) },
            onDismiss = {
                dialogs.renaming = null
                dialogs.focusPencilOf = ref
            },
        )
    }
    if (dialogs.forgettingAll) {
        ForgetAllDialog(
            babies = app.parentConnections.size,
            parents = app.babyConnections.size,
            // True only when no record and no key is left; false keeps the dialog open to retry.
            onConfirm = { controller.forgetAll().also { if (it) dialogs.forgettingAll = false } },
            onDismiss = { dialogs.forgettingAll = false },
        )
    }
    dialogs.forgetting?.let { ref ->
        val list = app.connectionsOf(ref.role)
        val c = list.firstOrNull { it.id == ref.id }
        // Bound to the local id: a connection that is gone (or whose slot was reused) closes it.
        if (c == null) {
            LaunchedEffect(ref) { dialogs.forgetting = null }
            return@let
        }
        val label = connectionLabel(c, list, ref.role)
        val forgotten = stringResource(R.string.native_ui_connections_forgotten, label)
        ForgetConnectionDialog(
            spec = ForgetSpec(label, ref.role, c.isDefault),
            onConfirm = {
                dialogs.forgetting = null
                // The controller re-checks: in use or no longer saved, nothing is deleted.
                controller.forgetConnection(ref.role, ref.id)
                dialogs.focusHeaderOf = ref.role
                // TalkBack hears "forgotten" only when the connection has really left the list; a
                // refusal (in use, already gone) stays silent. The controller updates the contract
                // before it returns, so the list read here is the settled one.
                // View.announceForAccessibility is kept: a Compose live region needs a node that
                // is on screen, and the forgotten row is not, so there is no equivalent that is
                // known to speak the same way under TalkBack.
                if (controller.app.value.connectionsOf(ref.role).none { it.id == ref.id }) {
                    view.announceForAccessibility(forgotten)
                }
            },
            onDismiss = { dialogs.forgetting = null },
        )
    }
}
