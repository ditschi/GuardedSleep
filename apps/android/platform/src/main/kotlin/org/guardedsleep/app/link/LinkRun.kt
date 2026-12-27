package org.guardedsleep.app.link

import java.security.SecureRandom
import org.guardedsleep.app.config.PairingPolicy
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.pairing.StoredOwnGate
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ParentDeviceStatus
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.LinkResume

/**
 * The first-pairing state of a run: what the invite or the stored record said, and what arrived.
 */
internal class PendingPairing(
    val psk: String,
    val turn: TurnCredentials?,
    val startedAt: ElapsedMs,
    val expiresAt: ElapsedMs?,
    var unreachableShown: Boolean = false,
    /** The joining parent's check code, kept for every later state of the pairing screen. */
    var checkCode: String? = null,
    /** The parent secret of a stored pairing (a pending first pairing has none yet). */
    val parentSecret: ByteArray? = null,
    /**
     * The pairing's mailbox set: the invite's (baby: the one it built) or the stored record's.
     * Empty opens no relay mailbox; there is no fallback to settings or defaults.
     */
    val mailboxes: List<StoredMailbox> = emptyList(),
    /**
     * Secret and mailbox set the core reported before the first verification saved the record (the
     * events can come before or after the `connected` status).
     */
    var pinnedSecret: ByteArray? = null,
    var receivedMailboxes: List<StoredMailbox>? = null,
    /**
     * The first-pairing window (Unix seconds): the expiry of the invite, then the last
     * `window_until_s` of `ParentPinned`. Null once the baby acknowledged the secret.
     */
    var pinUntilS: Long? = null,
    /** The peer's device name once known: the default connection name. Never logged. */
    var peerDeviceName: String? = null,
    /** The link verified in this pairing run, so the first record carries the flag. */
    var connected: Boolean = false,
    /** The stored pairing's manager permission, handed to the core at start (baby only). */
    val manager: Boolean = false,
    /** The stored name of the parent device, the core's first value for the manage list. */
    val parentName: String = "",
    /**
     * Baby: the name the user gave this parent device on the baby unit, empty when none; the core
     * prefers it to the announced name (`one-quiet-rule`). Never logged.
     */
    val savedName: String = "",
    /** Baby tombstone: the Unix second the parent device was removed; null for a live pairing. */
    val removedAtS: Long? = null,
    /** Baby: the gate values this parent set for its own link; restored after the start. */
    val ownGate: StoredOwnGate? = null,
) {
    companion object {
        /** A pairing run from a stored record: it resumes monitoring, nothing is first-verified. */
        fun forStored(stored: StoredPairing, now: ElapsedMs) =
            PendingPairing(
                stored.pskB64url,
                stored.turn,
                now,
                null,
                parentSecret = stored.parentSecretB64url?.let { PairingPayload.decodePsk(it) },
                mailboxes = stored.mailboxes,
                pinUntilS = stored.pinUntilS,
                manager = stored.manager,
                parentName = stored.connectionName.orEmpty(),
                savedName = stored.connectionName.takeIf { stored.nameByUser }.orEmpty(),
                removedAtS = stored.removedAtS,
                ownGate = stored.ownGate,
            )

        /** The baby's own invite: it expires with the QR code. */
        fun forInvite(payload: PairingPayload, urls: List<String>, now: ElapsedMs) =
            PendingPairing(
                payload.pskB64url,
                null,
                now,
                now + PairingPolicy.QR_VALIDITY_MS,
                pinUntilS = payload.expiresAtEpochSec,
                mailboxes = storedMailboxesFor(urls),
            )

        /**
         * The parent's scanned code: no expiry of its own, the invite's window is the pin window.
         */
        fun forScannedCode(payload: PairingPayload, now: ElapsedMs) =
            PendingPairing(
                payload.pskB64url,
                null,
                now,
                null,
                pinUntilS = payload.expiresAtEpochSec,
                mailboxes = storedMailboxesFor(payload.signalingUrls),
            )
    }
}

/** An invite the baby shows: the text for the QR code and the run state that waits for the scan. */
internal class BabyInvite(val text: String, val pending: PendingPairing) {
    companion object {
        /**
         * A fresh invite, or null when there is no mailbox or the core refuses these addresses.
         * [lanUrl], the baby's own listener, comes first in the code but is not one of the baby's
         * mailboxes: the core learns its own address from the listener (`LanListener`).
         */
        fun create(
            urls: List<String>,
            random: SecureRandom,
            clock: Clock,
            lanUrl: String? = null,
        ): BabyInvite? {
            if (urls.isEmpty()) return null
            val psk = ByteArray(PairingPolicy.PSK_BYTES).also(random::nextBytes)
            val now = ElapsedMs(clock.elapsedMs())
            val payload = PairingPayload.create(psk, listOfNotNull(lanUrl) + urls, clock.wallMs())
            // The core refuses an invite for these addresses (e.g. a public ws:// address).
            val text = payload.toInviteText() ?: return null
            return BabyInvite(text, PendingPairing.forInvite(payload, urls, now))
        }
    }
}

/** One monitoring or pairing run of the [LinkController]: its role, slot and runner. */
internal class Run(
    val id: Int,
    val role: Role,
    /** The pairing slot this run reads and writes. */
    val slot: ConnectionId,
    var pending: PendingPairing?,
    var monitoring: Boolean,
    private val pairings: RolePairings,
) {
    val store: PairingStore
        get() = pairings.store(role, slot)

    lateinit var runner: LinkRunner

    /** Baby with several parent pairings: the runs of the other pairings under the same hub. */
    @Volatile var extras: List<Run> = emptyList()

    /** The primary and its extras: every link the baby session serves. */
    val allLinks: List<Run>
        get() = listOf(this) + extras

    /** The shared hub of this run and its seat in it; null for a run of one link. */
    var hub: BabyHubHost? = null
    /** The core's link id of this run in the hub (the index of a saved link; ids can skip). */
    var seatIndex = 0

    /** The hub's row state of this parent in the baby unit's list; null outside monitoring. */
    @Volatile var rowStatus: ParentDeviceStatus? = null

    /**
     * The [TombstoneStore] slot of a tombstone seat (it answers `places_removed` only), else null.
     */
    var tombstoneSlot: Int? = null
    var autoListenDone = false

    /** Parent: heartbeats received from the baby in this run (gate log only). */
    var heartbeatsRx = 0

    /** The persisted hub bits this run resumes from (baby hub only; null for a user start). */
    var resume: LinkResume? = null

    /** The parent tapped "OK, stop here too" and waits for the core to say stopped. */
    @Volatile var ackStopPending = false
    var lastOwnBatteryAt: ElapsedMs? = null

    /** The link of this run is verified right now (last status connected; the hub's trust bit). */
    @Volatile var verified = false

    /**
     * `LastUsedKeeper` state: the day already in the record, a write in flight, the last failure.
     */
    @Volatile var lastUsedWritten: Int? = null
    @Volatile var lastUsedWriting = false
    @Volatile var lastUsedFailedAtMs: Long? = null

    /** `OwnGateKeeper` state: the values waiting for the pause to end and the count of changes. */
    var ownGateWanted: StoredOwnGate? = null
    var ownGateDirty = false
    var ownGateStamp = 0

    /** True from the restore input until its echo arrives: that event is no change to show. */
    @Volatile var ownGateRestoring = false
}

/** What [LinkController] starts a run from. */
internal class RunSpec(
    val role: Role,
    /** The pairing slot the run reads and writes. */
    val slot: ConnectionId,
    val pending: PendingPairing,
    val pairedBefore: Boolean,
    val monitoring: Boolean,
    /** True for a pairing run (first verification not yet saved), false for a stored record. */
    val isPending: Boolean,
    /** The link verified once since the user started monitoring (kept across a restart). */
    val connectedSinceStart: Boolean = false,
    /** A resume after a restart: the persisted hub bits of this pairing; null for a user start. */
    val resume: LinkResume? = null,
) {
    /** The same run without monitoring (a pairing shown or checked, not supervised). */
    fun withoutMonitoring() =
        RunSpec(role, slot, pending, pairedBefore, false, isPending, connectedSinceStart, resume)

    /** This run as a resume after a restart (when [on]): it starts from [stored]'s hub bits. */
    fun resumingFrom(stored: StoredPairing, on: Boolean) =
        if (!on) this
        else
            RunSpec(
                role,
                slot,
                pending,
                pairedBefore,
                monitoring,
                isPending,
                connectedSinceStart,
                LinkResume(stored.resumeInGrace, stored.trustedInSession),
            )

    companion object {
        /** A first pairing: not monitoring, nothing saved until the first verification. */
        fun pairing(role: Role, slot: ConnectionId, pending: PendingPairing) =
            RunSpec(
                role,
                slot,
                pending,
                pairedBefore = false,
                monitoring = false,
                isPending = true,
            )

        /** A saved pairing, resumed or restarted by the user. */
        fun stored(
            role: Role,
            slot: ConnectionId,
            stored: StoredPairing,
            nowMs: Long,
        ) =
            RunSpec(
                role,
                slot,
                PendingPairing.forStored(stored, ElapsedMs(nowMs)),
                stored.pairedBefore,
                monitoring = true,
                isPending = false,
                connectedSinceStart = stored.connectedSinceStart,
            )
    }
}
