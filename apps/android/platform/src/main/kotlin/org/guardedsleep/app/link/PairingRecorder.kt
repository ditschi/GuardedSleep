package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.ConnectionName
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.signalingUrls
import org.guardedsleep.app.pairing.toStored
import uniffi.guardedsleep_core.InviteMailbox

/**
 * Writes what the core reports during a run (pinned secret, mailbox set, peer name) to the record.
 */
internal class PairingRecorder(
    private val pairings: RolePairings,
    private val onNamed: () -> Unit,
) {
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

    /** Writes the pending pairing as the stored record (the first verification happened). */
    fun savePending(r: Run, pending: PendingPairing) {
        val received = pending.receivedMailboxes
        r.store.save(
            StoredPairing(
                pending.psk,
                (received ?: pending.mailboxes).signalingUrls(),
                true,
                pending.turn,
                pending.pinnedSecret?.let { PairingPayload.b64(it) },
                received ?: pending.mailboxes,
                pending.pinUntilS,
                // A new pairing has no name of the user's yet.
                connectionName = pending.peerDeviceName?.let(ConnectionName::fromPeerDevice),
                connectedSinceStart = pending.connected,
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
        pairings.nameIfUnset(r.role, r.slot, name)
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
