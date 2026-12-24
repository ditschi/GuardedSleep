package org.guardedsleep.app.link

import android.util.Log
import org.guardedsleep.app.pairing.DefaultNames
import org.guardedsleep.app.pairing.PairingId
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.chooseName
import org.guardedsleep.app.pairing.signalingUrls
import org.guardedsleep.app.pairing.toStored
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.InviteMailbox

/**
 * Writes what the core reports during a run (pinned secret, mailbox set, peer name) to the record.
 */
internal class PairingRecorder(
    private val pairings: RolePairings,
    private val defaultNames: DefaultNames,
    private val onNamed: () -> Unit,
    /** Wall-clock now (epoch ms), for the add time on the baby unit's list. */
    private val wallMs: () -> Long = { System.currentTimeMillis() },
) {
    /**
     * The default name a record got at its first save because the peer's name was not known yet
     * (the baby pins before it hears the parent's name). The peer's name replaces it once, while
     * the user has not changed it.
     */
    private val defaultAssigned = java.util.concurrent.ConcurrentHashMap<ConnectionId, String>()

    /**
     * `ParentPinned`: keep the secret (and the first-pairing window) next to the PSK. This is
     * binding **persist before send**: the parent's core emits it before every action that carries
     * the raw secret and the runner executes the actions of one output in order on this thread, so
     * the record is durable (fsync, then rename) before the baby can have pinned a secret this
     * phone would lose in a restart. A failure throws; the runner then drops the rest of the batch
     * (the secret is not sent) and the core emits the event again with its next resend. The baby
     * pins at this event, which completes its pairing. Never logged.
     *
     * Returns the still-pending pairing that was saved by this call, or null when the run already
     * had a stored record.
     */
    fun persistParentSecret(r: Run, secret: ByteArray, untilS: Long?): PendingPairing? {
        val pending = r.pending
        if (pending == null) {
            check(r.store.setParentSecret(PairingPayload.b64(secret), untilS)) {
                "no pairing record to hold the parent secret"
            }
            return null
        }
        pending.pinnedSecret?.fill(0)
        pending.pinnedSecret = secret.copyOf()
        pending.pinUntilS = untilS
        // The attempt is verified at this point, so the pairing is real.
        savePending(r, pending)
        return pending
    }

    /** The device was added during monitoring: its row says when (display only, sealed). */
    fun markAdded(r: Run) {
        val at = wallMs()
        // Display only, so a failed write costs the line, not the pairing; one line, no PII.
        if (runCatching { r.store.update { it.copy(addedAtMs = at) } }.isFailure) {
            runCatching { Log.w("PairingRecorder", "add time not stored") }
        }
    }

    /** Writes the pending pairing as the stored record (the first verification happened). */
    fun savePending(r: Run, pending: PendingPairing) {
        val received = pending.receivedMailboxes
        val name = pairings.chooseName(r.role, r.slot, pending.peerDeviceName, defaultNames)
        if (pending.peerDeviceName == null) defaultAssigned[r.slot] = name
        else defaultAssigned.remove(r.slot)
        val existing = r.store.load()
        // The permission default (`parent-manager-role`): only the first parent saved on an empty
        // list is a manager; a second save of the same pairing keeps what the owner set since.
        val manager =
            existing?.manager ?: (r.role == Role.BABY && pairings.savedIds(Role.BABY).isEmpty())
        r.store.save(
            StoredPairing(
                pending.psk,
                (received ?: pending.mailboxes).signalingUrls(),
                true,
                pending.turn,
                pending.pinnedSecret?.let { PairingPayload.b64(it) },
                received ?: pending.mailboxes,
                pending.pinUntilS,
                // The name is part of this very save: the peer's name, else a free default. The
                // record's own slot does not count as used (the parent saves twice).
                connectionName = name,
                connectedSinceStart = pending.connected,
                // A second save of the same pairing (the parent saves twice) keeps its id.
                pairingId = existing?.pairingId ?: PairingId.random(),
                manager = manager,
            )
        )
    }

    /** The peer's device name becomes the connection name while the user chose none. */
    fun nameFromPeer(r: Run, name: String) {
        val pending = r.pending
        if (pending != null) {
            pending.peerDeviceName = name
            return
        }
        val current = pairings.store(r.role, r.slot).load()?.connectionName
        if (current != null && defaultAssigned.remove(r.slot) == current) {
            pairings.rename(
                r.role,
                r.slot,
                pairings.chooseName(r.role, r.slot, name, defaultNames),
                byUser = false,
            )
        } else {
            pairings.nameIfUnset(r.role, r.slot, name)
        }
        onNamed()
    }

    /** The baby's current mailbox set replaces the stored one. */
    fun persistMailboxes(r: Run, mailboxes: List<InviteMailbox>) {
        // The core already left the project server out while the off switch is on.
        val set = mailboxes.map { it.toStored() }
        val pending = r.pending
        if (pending != null) pending.receivedMailboxes = set else r.store.setMailboxes(set)
    }
}
