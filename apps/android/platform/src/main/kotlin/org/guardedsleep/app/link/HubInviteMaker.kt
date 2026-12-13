package org.guardedsleep.app.link

import java.security.SecureRandom
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState

/** What a hub invite is built from; all of it is the controller's own state. */
internal class InviteMakerParts(
    val settings: StateFlow<SettingsState>,
    val connections: ConnectionBook,
    val pairings: RolePairings,
    val lanSession: LanSession,
    val random: SecureRandom,
    val clock: Clock,
    val deviceName: () -> String,
    val runSlot: RunSlot,
)

/**
 * The pending link of a hub invite: the same invite a baby shows, built on the hub's request. It
 * decides nothing; the core's hub does.
 */
internal class HubInviteMaker(private val parts: InviteMakerParts) : InviteMaker {
    override fun make(): BuiltInvite? {
        val s = parts.settings.value
        val slot = parts.connections.newPairingId(Role.BABY) ?: return null
        val invite =
            BabyInvite.create(
                inviteUrls(s),
                parts.random,
                parts.clock,
                parts.lanSession.inviteUrl(),
            ) ?: return null
        val spec = RunSpec.pairing(Role.BABY, slot, invite.pending)
        val config = buildLinkConfig(spec, s, parts.deviceName(), parts.random.newCoreSeed())
        val r = Run(parts.runSlot.nextId(), Role.BABY, slot, invite.pending, true, parts.pairings)
        return BuiltInvite(r, config, invite.text)
    }

    override fun admit(run: Run) {
        run.pending?.let { parts.lanSession.admitPending(run, it.psk) }
    }

    override fun release(run: Run) {
        // A pending key frees its admission slot; a saved pairing keeps its own.
        if (run.slot !in parts.pairings.savedIds(Role.BABY)) parts.lanSession.forgotten(run.slot)
    }
}
