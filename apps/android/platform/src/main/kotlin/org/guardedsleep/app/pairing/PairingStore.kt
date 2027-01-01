package org.guardedsleep.app.pairing

import java.io.File
import java.security.SecureRandom
import java.util.concurrent.ConcurrentHashMap
import org.guardedsleep.app.ui.model.ConnectionCap
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.RoleCaps
import org.json.JSONArray
import org.json.JSONObject
import uniffi.guardedsleep_core.InviteMailbox
import uniffi.guardedsleep_core.MailboxKind
import uniffi.guardedsleep_core.maxSavedParentLinks

data class TurnCredentials(val url: String, val username: String, val credential: String) {
    // The password must never reach logs through string templates.
    override fun toString(): String = "TurnCredentials(url=<redacted>, credential=<redacted>)"
}

/** One mailbox of the pairing's set: `kind` is `relay` or `lan` (the core's wire names). */
data class StoredMailbox(val kind: String, val url: String) {
    /** The core's entry. A kind this build does not know is no address. */
    fun toInviteMailbox(): InviteMailbox? =
        when (kind) {
            "relay" -> MailboxKind.RELAY
            "lan" -> MailboxKind.LAN
            else -> null
        }?.let { InviteMailbox(it, url) }
}

/**
 * The set a URL list stands for (`wss://` a relay, `ws://` a LAN mailbox), as an invite carries it.
 */
fun storedMailboxesFor(urls: List<String>): List<StoredMailbox> =
    PairingPayload.mailboxesFor(urls).map { it.toStored() }

fun InviteMailbox.toStored(): StoredMailbox =
    StoredMailbox(
        when (kind) {
            MailboxKind.RELAY -> "relay"
            MailboxKind.LAN -> "lan"
        },
        url,
    )

/**
 * The signaling URLs of a stored set: the relay and LAN entries only. An earlier alpha record may
 * still name a removed kind, which is no address to open.
 */
internal fun List<StoredMailbox>.signalingUrls(): List<String> = filter {
    it.kind == "relay" || it.kind == "lan"
}
    .map { it.url }

/** One saved pairing (1 baby + 1 parent); a phone keeps up to [RolePairings.capOf] per role. */
data class StoredPairing(
    val pskB64url: String,
    val signalingUrls: List<String>,
    /** The PSK verified at least once, so a later mismatch is never terminal (ADR-017 §3a). */
    val pairedBefore: Boolean,
    val turn: TurnCredentials? = null,
    /**
     * The pinned parent secret (base64url of 32 bytes): the baby's pinned parent, or the secret the
     * parent drew (acknowledged or not). Null before the first pairing completed. The record holds
     * it durably before the parent sends it to the baby (persist before send).
     */
    val parentSecretB64url: String? = null,
    /**
     * The mailbox set, the parent's copy of the one the baby sent after a verification (empty: none
     * was received yet, [signalingUrls] is all there is).
     */
    val mailboxes: List<StoredMailbox> = emptyList(),
    /**
     * Parent: the end of the first-pairing window (Unix seconds, the invite expiry) while the baby
     * has not acknowledged the secret; the raw secret is never sent after it. Null once
     * acknowledged (and on the baby).
     */
    val pinUntilS: Long? = null,
    /**
     * The local connection name the user chose (or the peer's device name): null until there is
     * one. Sealed with the record, never sent to a peer or relay, never logged.
     */
    val connectionName: String? = null,
    /**
     * The link verified once since monitoring was last started by the user (the core's
     * `connected_since_start`, `quiet-until-first-connection`). Survives a process restart, cleared
     * on a user stop and on forget. Optional in the record: an older one reads as false.
     */
    val connectedSinceStart: Boolean = false,
    /**
     * Baby hub (`multi-parent-pairings`, join window): the core's two resume bits of this pairing's
     * link, persisted so a restarted process resumes the session instead of opening a new join
     * window. Non-secret. Cleared on a user start, a user stop and on forget.
     */
    val resumeInGrace: Boolean = false,
    val trustedInSession: Boolean = false,
    /**
     * The local calendar day (epoch day) a session last had a verified link with this peer
     * (`last-used-day`). Sealed with the record only; never sent, never logged.
     */
    val lastUsedDay: Int? = null,
    /**
     * The random id of this pairing (16 bytes, base64url), the key of the forget marker
     * (`baby-hub-five-parents` §5); null on a record that has none yet. Sealed with the record,
     * never sent, never logged.
     */
    val pairingId: PairingId? = null,
    /**
     * Baby: this parent may remove parent devices that are not connected (`parent-manager-role`).
     * Sealed with the record, never sent, never logged; an older record reads as false.
     */
    val manager: Boolean = false,
    /**
     * Baby tombstone (`parent-manager-role`): the Unix second a manager removed this parent device.
     * Only a [TombstoneStore] record carries it; it keeps the key material the `places_removed`
     * proof needs and nothing else.
     */
    val removedAtS: Long? = null,
    /**
     * Baby: the gate values this parent device set for its own link (`parent-adjusts-sensitivity`
     * D7), so a restart brings them back. Null follows the baby's default. Sealed with the record
     * and deleted with it; never sent, never logged.
     */
    val ownGate: StoredOwnGate? = null,
    /**
     * Baby: the user renamed this parent device on the baby unit (`connectionName` is then the
     * user's, not a copy of the announced name). Only then the core uses it in the child-state
     * lines, so a parent that renames its own device still updates an untouched row. Sealed with
     * the record; never sent, never logged.
     */
    val nameByUser: Boolean = false,
    /**
     * Baby: the wall-clock instant (epoch ms) this parent device was added during monitoring, by
     * the baby unit's own invite or a parent's (`baby-unit-invite`); null for any other pairing.
     * Display only (the row's "Added today at"); sealed with the record, never sent, never logged.
     */
    val addedAtMs: Long? = null,
) {
    /** Something that only a user start, a user stop or forgetting ends. */
    val hasSessionState: Boolean
        get() = connectedSinceStart || resumeInGrace || trustedInSession

    fun withoutSessionState() =
        copy(connectedSinceStart = false, resumeInGrace = false, trustedInSession = false)

    // The PSK, the parent secret and the connection name must never reach logs through string
    // templates.
    override fun toString(): String =
        "StoredPairing(pairedBefore=$pairedBefore, urls=${signalingUrls.size}, " +
            "pinned=${parentSecretB64url != null}, mailboxes=${mailboxes.size})"
}

/**
 * A parent's own gate values: a linear RMS threshold, a hold and a window in milliseconds. An entry
 * stored before the window existed has none and gets the 20 s default.
 */
data class StoredOwnGate(
    val threshold: Double,
    val holdMs: Long,
    val windowMs: Long = DEFAULT_WINDOW_MS,
) {
    /** The values the core accepts: its window is at least twice the hold. */
    fun normalized() = copy(windowMs = maxOf(windowMs, holdMs * 2))

    companion object {
        const val DEFAULT_WINDOW_MS = 20_000L
    }
}

/** The rules of a local connection name: free text of 1 to 30 characters. */
object ConnectionName {
    const val MAX_LENGTH = ConnectionUi.MAX_NAME_LENGTH

    /** The trimmed name, or null when it is empty or longer than [MAX_LENGTH] characters. */
    fun normalize(text: String): String? {
        val t = text.trim()
        return t.takeIf { it.isNotEmpty() && it.codePointCount(0, it.length) <= MAX_LENGTH }
    }

    /** A peer's device name as a default name: trimmed and cut to [MAX_LENGTH], null if blank. */
    fun fromPeerDevice(text: String): String? {
        val t = text.trim()
        if (t.isEmpty()) return null
        val end =
            if (t.codePointCount(0, t.length) <= MAX_LENGTH) t.length
            else t.offsetByCodePoints(0, MAX_LENGTH)
        return t.substring(0, end).trim().ifEmpty { null }
    }
}

/**
 * The fields of a saved pairing that the lists show, none of them a secret: the PSK, the parent
 * secret and the TURN credentials stay in the sealed record. Kept in memory by [PairingStore], so
 * the main thread lists the pairings without a Keystore call.
 */
class PairingSummary
private constructor(
    val connectionName: String?,
    val lastUsedDay: Int?,
    val manager: Boolean,
    val addedAtMs: Long?,
    val mailboxUrls: List<String>,
) {
    // A name, a date and a mailbox address never reach logs through string templates.
    override fun toString(): String = "PairingSummary(<redacted>)"

    companion object {
        /** The values as a load of the record returns them (see [PairingStore.loadResult]). */
        fun of(pairing: StoredPairing) =
            PairingSummary(
                pairing.connectionName?.ifEmpty { null },
                pairing.lastUsedDay?.takeIf { it >= LastUsedDay.MIN },
                pairing.manager,
                pairing.addedAtMs?.takeIf { it >= 0 },
                pairing.mailboxes.map { it.url },
            )
    }
}

/** The outcome of [PairingStore.loadResult]. */
sealed interface PairingLoad {
    /** No pairing (never saved, or unrecoverable and deleted). */
    data object Absent : PairingLoad

    /** The record is kept but cannot be read right now (Keystore busy, device still locked). */
    data object Unreadable : PairingLoad

    class Loaded(val pairing: StoredPairing) : PairingLoad
}

/**
 * PSK, server list and TURN credentials sealed with [PairingCipher] in an app-private file. Plain
 * preferences never hold pairing material (guardrail 7.2).
 */
class PairingStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

    /**
     * What the lists show of the record, read without the store lock (another thread may hold it
     * during a slow Keystore call). Null until the record was read or saved once, and when there is
     * none; [loadResult] then tells which. Written under the store lock only.
     */
    @Volatile
    var summary: PairingSummary? = null
        private set

    /** The pairing, or null when there is none or it cannot be read right now (never cleared). */
    @Synchronized fun load(): StoredPairing? = (loadResult() as? PairingLoad.Loaded)?.pairing

    /**
     * Like [load] but tells "none" from "temporarily unreadable": an unrecoverable record is
     * deleted ([PairingLoad.Absent]); a transient failure keeps it ([PairingLoad.Unreadable]).
     */
    @Synchronized
    fun loadResult(): PairingLoad =
        readRecord().also {
            when (it) {
                PairingLoad.Absent -> summary = null
                is PairingLoad.Loaded -> summary = PairingSummary.of(it.pairing)
                // A passing condition says nothing about the record: what is known stays.
                PairingLoad.Unreadable -> Unit
            }
        }

    private fun readRecord(): PairingLoad {
        val o =
            when (val r = sealed.read()) {
                SealedRead.Absent,
                SealedRead.Cleared -> return PairingLoad.Absent
                is SealedRead.Unreadable -> return PairingLoad.Unreadable
                is SealedRead.Value -> r.json
            }
        // A well-formed file with missing fields is treated like an unreadable one.
        return runCatching<PairingLoad> {
                val urls =
                    o.getJSONArray("s").let { a -> (0 until a.length()).map { a.getString(it) } }
                val turn = o.optJSONObject("t")?.let(::turnCredentialsFromJson)
                val mailboxes =
                    o.optJSONArray("m")?.let { a ->
                        (0 until a.length()).map {
                            val m = a.getJSONObject(it)
                            StoredMailbox(m.getString("k"), m.getString("u"))
                        }
                    } ?: emptyList()
                PairingLoad.Loaded(
                    StoredPairing(
                        o.getString("k"),
                        urls,
                        o.optBoolean("p", false),
                        turn,
                        o.optString("ps").ifEmpty { null },
                        mailboxes,
                        o.optLong("pu", -1L).takeIf { it >= 0 },
                        o.optString("n").ifEmpty { null },
                        o.optBoolean("cs", false),
                        o.optBoolean("rg", false),
                        o.optBoolean("ts", false),
                        // Optional: an older record has none. A value no calendar could hold reads
                        // as none (the upper bound needs today and is applied by the lists).
                        o.optLong("lu", -1L)
                            .takeIf { it in LastUsedDay.MIN..Int.MAX_VALUE }
                            ?.toInt(),
                        o.optString("pi").ifEmpty { null }?.let(::PairingId),
                        o.optBoolean("mg", false),
                        o.optLong("ra", -1L).takeIf { it >= 0 },
                        o.optJSONObject("g")?.let {
                            StoredOwnGate(
                                it.getDouble("t"),
                                it.getLong("h"),
                                it.optLong("w", StoredOwnGate.DEFAULT_WINDOW_MS),
                            )
                        },
                        o.optBoolean("nu", false),
                        o.optLong("aa", -1L).takeIf { it >= 0 },
                    )
                )
            }
            .getOrElse {
                sealed.clear()
                PairingLoad.Absent
            }
    }

    @Synchronized
    fun save(pairing: StoredPairing) {
        val o =
            JSONObject()
                .put("k", pairing.pskB64url)
                .put("s", JSONArray(pairing.signalingUrls))
                .put("p", pairing.pairedBefore)
        pairing.turn?.let { o.put("t", it.toJson()) }
        pairing.parentSecretB64url?.let { o.put("ps", it) }
        pairing.pinUntilS?.let { o.put("pu", it) }
        pairing.connectionName?.let { o.put("n", it) }
        if (pairing.connectedSinceStart) o.put("cs", true)
        if (pairing.resumeInGrace) o.put("rg", true)
        if (pairing.trustedInSession) o.put("ts", true)
        pairing.lastUsedDay?.let { o.put("lu", it) }
        pairing.pairingId?.let { o.put("pi", it.value) }
        if (pairing.manager) o.put("mg", true)
        pairing.removedAtS?.let { o.put("ra", it) }
        if (pairing.nameByUser) o.put("nu", true)
        pairing.addedAtMs?.let { o.put("aa", it) }
        pairing.ownGate?.let {
            o.put(
                "g",
                JSONObject().put("t", it.threshold).put("h", it.holdMs).put("w", it.windowMs),
            )
        }
        if (pairing.mailboxes.isNotEmpty()) {
            o.put(
                "m",
                JSONArray(
                    pairing.mailboxes.map { JSONObject().put("k", it.kind).put("u", it.url) }
                ),
            )
        }
        // A caller that sends the parent secret to the baby after `save` returned must find it
        // again after a crash; `write` syncs before the rename and throws on failure.
        sealed.write(o)
        // Only now: a write that threw left the old record in place.
        summary = PairingSummary.of(pairing)
    }

    /**
     * Load, change and save under one hold of the store lock, so a concurrent write of the core
     * thread (parent secret, mailbox set) is never overwritten with stale data. [change] returns
     * the record to save, or null to leave it alone. False when there is no readable record or
     * nothing was saved.
     */
    @Synchronized
    fun update(change: (StoredPairing) -> StoredPairing?): Boolean {
        val stored = load() ?: return false
        save(change(stored) ?: return false)
        return true
    }

    @Synchronized
    fun markPairedBefore() {
        update { if (it.pairedBefore) null else it.copy(pairedBefore = true) }
    }

    /**
     * Stores the parent secret and the first-pairing window in the same encrypted record. False
     * when there is no pairing yet (the caller keeps the secret until the record exists). Throws
     * when the record cannot be written.
     */
    @Synchronized
    fun setParentSecret(secretB64url: String, pinUntilS: Long? = null): Boolean {
        return update { it.copy(parentSecretB64url = secretB64url, pinUntilS = pinUntilS) }
    }

    /**
     * Replaces the stored mailbox set (the baby's update). The URL list derived from it is kept for
     * the record format only; the platform opens the set, never the list. False when there is no
     * pairing yet.
     */
    @Synchronized
    fun setMailboxes(mailboxes: List<StoredMailbox>): Boolean {
        val urls = mailboxes.signalingUrls()
        return update {
            it.copy(mailboxes = mailboxes, signalingUrls = urls.ifEmpty { it.signalingUrls })
        }
    }

    /** Takes no lock: a write replaces the file in one step, so it never looks missing. */
    fun exists(): Boolean = sealed.exists()

    /** Deletes the file and the key alias; true when both are gone. */
    @Synchronized
    fun clear(): Boolean =
        try {
            sealed.clear()
        } finally {
            summary = null
        }
}

/**
 * Which pairing is the default of a role: a local id, no secret, so it is read without the Keystore
 * (a busy Keystore must never change which pairing a start uses).
 */
interface DefaultPairingMarker {
    fun get(role: Role): ConnectionId?

    fun set(role: Role, id: ConnectionId?)

    /** Kept in memory only (tests). */
    class InMemory : DefaultPairingMarker {
        private val ids = ConcurrentHashMap<Role, ConnectionId>()

        override fun get(role: Role): ConnectionId? = ids[role]

        override fun set(role: Role, id: ConnectionId?) {
            if (id == null) ids.remove(role) else ids[role] = id
        }
    }

    /** One small plain file per role under [dir]. */
    class Files(private val dir: File) : DefaultPairingMarker {
        private fun file(role: Role) = File(dir, "pairing-default-${role.name.lowercase()}")

        override fun get(role: Role): ConnectionId? = runCatching {
            file(role).takeIf { it.exists() }?.readText()?.trim()
        }
            .getOrNull()
            ?.ifEmpty { null }
            ?.let(::ConnectionId)

        override fun set(role: Role, id: ConnectionId?) {
            runCatching {
                if (id == null) {
                    file(role).delete()
                } else {
                    // Replaced in one step: a read takes no lock and must not see an empty file.
                    val tmp = File(dir, "${file(role).name}.tmp")
                    tmp.writeText(id.value)
                    tmp.renameTo(file(role))
                }
            }
        }
    }
}

/** The random id of one pairing, base64url of 16 bytes: the key of the forget marker. */
@JvmInline
value class PairingId(val value: String) {
    // Never printed: it names a pairing.
    override fun toString(): String = "PairingId(<redacted>)"

    companion object {
        private const val BYTES = 16

        /** A fresh random id: 16 bytes of [random] (a CSPRNG), base64url without padding. */
        fun random(random: SecureRandom = SecureRandom()): PairingId =
            PairingId(PairingPayload.b64(ByteArray(BYTES).also(random::nextBytes)))
    }
}

/**
 * "Forgetting <pairing_id>": written after the hub confirmed the forget and before the record is
 * deleted, so a crash in between is completed at the next start (`baby-hub-five-parents` §5). It
 * names the pairing by its random id, never by slot, because slots are reused. Plain files hold no
 * secret.
 */
interface ForgetMarker {
    /** The pairing ids whose forgetting started and has not finished. */
    fun pending(): Set<PairingId>

    fun write(pairingId: PairingId)

    fun clear(pairingId: PairingId)

    /** Kept in memory only (tests). */
    class InMemory : ForgetMarker {
        private val ids = linkedSetOf<PairingId>()

        override fun pending(): Set<PairingId> = ids.toSet()

        override fun write(pairingId: PairingId) {
            ids += pairingId
        }

        override fun clear(pairingId: PairingId) {
            ids -= pairingId
        }
    }

    /** One small plain file per pairing id under [dir]. */
    class Files(private val dir: File) : ForgetMarker {
        private fun file(id: PairingId) = File(dir, "$PREFIX${id.value}")

        override fun pending(): Set<PairingId> =
            dir.list()
                .orEmpty()
                .filter { it.startsWith(PREFIX) }
                .map { PairingId(it.removePrefix(PREFIX)) }
                .toSet()

        override fun write(pairingId: PairingId) {
            file(pairingId).writeText("")
        }

        override fun clear(pairingId: PairingId) {
            file(pairingId).delete()
        }

        private companion object {
            const val PREFIX = "pairing-forgetting-"
        }
    }
}

/** One saved pairing of a role as the lists show it. The name is never part of [toString]. */
class SavedPairing(
    /** The stable local id: the slot the record lives in. */
    val id: ConnectionId,
    /** The connection name, null while there is none (the UI shows a numbered default). */
    val name: String?,
    val isDefault: Boolean,
    /** The local day (epoch day) of the last verified session; never part of [toString]. */
    val lastUsedDay: Int? = null,
    /** Baby: the saved parent may manage this device; never part of [toString]. */
    val manager: Boolean = false,
    /** Baby: when this parent device was added (epoch ms); never part of [toString]. */
    val addedAtMs: Long? = null,
) {
    override fun toString(): String = "SavedPairing(id=$id, isDefault=$isDefault)"
}

/**
 * The saved pairings of this phone: up to [capOf] per role, each in its own sealed file under its
 * own Keystore key, so forgetting one never touches another. The slot index is the stable local id
 * ("1", "2"). The first slot is the file of the one-pairing layout, so an update keeps it as the
 * first entry. Only the pairings of the session role are used.
 *
 * The reads the main thread makes ([savedIds], [freeId], [defaultId], [markedDefaultId], [list])
 * take no lock, so a slow Keystore call of another thread never blocks them; changes of several
 * steps hold the lock.
 */
class RolePairings(
    private val slots: Map<Role, List<PairingStore>>,
    /** The single-role file of the oldest layout; null when there is none to migrate. */
    private val legacy: PairingStore? = null,
    private val defaults: DefaultPairingMarker = DefaultPairingMarker.InMemory(),
    /** The caps these slots were sized for; tests build a graph with other caps than [CAPS]. */
    val caps: RoleCaps = CAPS,
    /** The marker of the forget order: written after the hub confirmed, cleared after deletion. */
    val forgetMarker: ForgetMarker = ForgetMarker.InMemory(),
    /** Baby: the removed parent devices whose `places_removed` notice is still owed. */
    val tombstones: TombstoneStore = InMemoryTombstoneStore(),
    /** Parent: set while the "removed" card waits for OK; it names no device. */
    val removedMarker: RemovedMarker = RemovedMarker.InMemory(),
) {
    init {
        require(slots.all { (role, list) -> list.size == caps[role].count }) { "one slot per cap" }
    }

    /** The store of [role]'s default pairing, or the first slot while there is none. */
    operator fun get(role: Role): PairingStore = store(role, defaultId(role) ?: ids(role).first())

    /** The ids of all slots of [role], in slot order. */
    fun ids(role: Role): List<ConnectionId> =
        slotsOf(role).indices.map { ConnectionId((it + 1).toString()) }

    fun store(role: Role, id: ConnectionId): PairingStore {
        val list = slotsOf(role)
        val index = id.value.toIntOrNull()?.minus(1)
        return requireNotNull(index?.let { list.getOrNull(it) }) { "no pairing slot ${id.value}" }
    }

    /** The ids of the slots that hold a pairing (readable or not), in slot order. */
    fun savedIds(role: Role): List<ConnectionId> = ids(role).filter { store(role, it).exists() }

    /** The first free slot, null at the cap. */
    fun freeId(role: Role): ConnectionId? = ids(role).firstOrNull { !store(role, it).exists() }

    /**
     * The pairings of [role] that are saved, with their names (null while unreadable or unset).
     * Only a record that was never read since the app started is opened here.
     */
    fun list(role: Role): List<SavedPairing> {
        // The parent shows only the user's marker (never an implied default); the baby unit keeps
        // using the first saved pairing when none is marked.
        val default = if (role == Role.PARENT) markedDefaultId(role) else defaultId(role)
        return savedIds(role).mapNotNull { row(role, it, it == default) }
    }

    /** The row of [id]; null when the record went away after its slot was seen as saved. */
    private fun row(role: Role, id: ConnectionId, isDefault: Boolean): SavedPairing? {
        val store = store(role, id)
        val summary =
            store.summary
                ?: when (val r = store.loadResult()) {
                    PairingLoad.Absent -> return null
                    PairingLoad.Unreadable -> null
                    is PairingLoad.Loaded -> PairingSummary.of(r.pairing)
                }
        return SavedPairing(
            id,
            summary?.connectionName,
            isDefault,
            summary?.lastUsedDay,
            summary?.manager == true,
            summary?.addedAtMs,
        )
    }

    /**
     * The default pairing of [role]: the one the user marked while it is still saved, else the
     * first saved one. Null when there is no pairing. Reads no sealed record.
     */
    fun defaultId(role: Role): ConnectionId? {
        val saved = savedIds(role)
        return defaults.get(role)?.takeIf { it in saved } ?: saved.firstOrNull()
    }

    /**
     * The pairing the user marked as default while it is still saved; no fallback. The parent's
     * automatic start and the "default" flag of the lists use this one, never the implied default.
     */
    fun markedDefaultId(role: Role): ConnectionId? =
        defaults.get(role)?.takeIf { it in savedIds(role) }

    /** Removes the default mark of [role]; the baby keeps falling back to its first pairing. */
    @Synchronized
    fun clearDefault(role: Role) {
        defaults.set(role, null)
    }

    /** Makes [id] the default of [role]; false when nothing is saved there. */
    @Synchronized
    fun setDefault(role: Role, id: ConnectionId): Boolean {
        if (id !in savedIds(role)) return false
        defaults.set(role, id)
        return true
    }

    /**
     * Renames a connection; false when [name] breaks [ConnectionName] or the pairing is gone.
     * [byUser] false is the automatic name from the peer, which never marks the name as the user's.
     */
    @Synchronized
    fun rename(role: Role, id: ConnectionId, name: String, byUser: Boolean = true): Boolean {
        val normalized = ConnectionName.normalize(name) ?: return false
        return store(role, id).update {
            it.copy(connectionName = normalized, nameByUser = it.nameByUser || byUser)
        }
    }

    /** Sets the manager permission of a saved baby-side pairing; false when it is gone. */
    @Synchronized
    fun setManager(role: Role, id: ConnectionId, enabled: Boolean): Boolean =
        store(role, id).update { if (it.manager == enabled) null else it.copy(manager = enabled) }

    /** Sets the name only while there is none (the peer's device name as the default). */
    @Synchronized
    fun nameIfUnset(role: Role, id: ConnectionId, name: String) {
        val device = ConnectionName.fromPeerDevice(name) ?: return
        store(role, id).update {
            if (it.connectionName == null) it.copy(connectionName = device) else null
        }
    }

    /** Deletes exactly one pairing with its file and Keystore key. */
    @Synchronized
    fun forget(role: Role, id: ConnectionId) {
        store(role, id).clear()
        if (defaults.get(role) == id) defaults.set(role, null)
    }

    /**
     * The random id of the pairing in [id]'s slot; a record without one gets it now. Null while the
     * record cannot be read or written.
     */
    @Synchronized
    fun pairingIdOf(role: Role, id: ConnectionId): PairingId? {
        val store = store(role, id)
        val stored = store.load() ?: return null
        stored.pairingId?.let {
            return it
        }
        val fresh = PairingId.random()
        return fresh.takeIf {
            runCatching { store.update { s -> s.copy(pairingId = fresh) } }.getOrDefault(false)
        }
    }

    /** Gives every readable record without a pairing id one (the first start after an update). */
    @Synchronized
    fun assignMissingIds() {
        Role.entries.forEach { role -> savedIds(role).forEach { pairingIdOf(role, it) } }
    }

    /**
     * The order after the hub confirmed the forget (`baby-hub-five-parents` §5): marker, then the
     * record and its Keystore key, then the marker goes. A crash in between is completed by
     * [completePendingForgets]. [pairingId] null (an unreadable record) forgets without a marker.
     */
    @Synchronized
    fun forgetMarked(role: Role, id: ConnectionId, pairingId: PairingId?) {
        pairingId?.let(forgetMarker::write)
        forget(role, id)
        if (pairingId != null && !store(role, id).exists()) forgetMarker.clear(pairingId)
    }

    /**
     * Completes every forget that a process death cut short, before a hub runs: the record that
     * carries the marked pairing id is deleted (never a new pairing in the same slot), then the
     * marker goes. Returns the slots that were deleted.
     */
    @Synchronized
    fun completePendingForgets(): List<Pair<Role, ConnectionId>> {
        val done = mutableListOf<Pair<Role, ConnectionId>>()
        for (marked in forgetMarker.pending()) {
            val complete = completeForget(marked, done)
            // An unreadable record may be the marked one: keep the marker for the next start.
            if (complete) forgetMarker.clear(marked)
        }
        return done
    }

    /**
     * Deletes the record(s) of [marked] into [done]; false when one could not be read or deleted.
     */
    private fun completeForget(
        marked: PairingId,
        done: MutableList<Pair<Role, ConnectionId>>,
    ): Boolean {
        var complete = true
        for ((role, id) in Role.entries.flatMap { r -> savedIds(r).map { r to it } }) {
            val loaded = store(role, id).loadResult()
            if (loaded is PairingLoad.Unreadable) complete = false
            if ((loaded as? PairingLoad.Loaded)?.pairing?.pairingId != marked) continue
            forget(role, id)
            if (store(role, id).exists()) complete = false else done += role to id
        }
        return complete
    }

    /** Every slot id of either role (a handle of the LAN listener is per slot id). */
    fun allIds(): List<ConnectionId> = Role.entries.flatMap(::ids).distinct()

    /**
     * Deletes every record of both roles with its temp file and key, the legacy file too, whether
     * or not a record can be read, and clears the default marks. Every deletion is tried; true only
     * when afterwards no file and no key is left (`manage-saved-connections` §6).
     */
    @Synchronized
    fun forgetAll(): Boolean {
        val stores = slots.values.flatten() + listOfNotNull(legacy)
        val cleared = stores.map { it.clear() }
        Role.entries.forEach { defaults.set(it, null) }
        return cleared.all { it } && stores.none { it.exists() }
    }

    private fun slotsOf(role: Role): List<PairingStore> =
        checkNotNull(slots[role]) { "no pairing slots for $role" }

    /**
     * Moves the legacy single pairing into the first slot of [role] (the role the install had
     * chosen), once. The pairing is sealed again under the slot's key, then the legacy file and key
     * are deleted. A failure or an unreadable legacy file keeps it, so the next start retries.
     */
    @Synchronized
    fun migrateLegacy(role: Role?) {
        val legacy = legacy ?: return
        if (role == null || !legacy.exists()) return
        val target = store(role, ids(role).first())
        if (target.exists()) {
            // An earlier run copied it and only the cleanup is missing.
            legacy.clear()
            return
        }
        val loaded = legacy.loadResult() as? PairingLoad.Loaded ?: return
        if (runCatching { target.save(loaded.pairing) }.isSuccess) legacy.clear()
    }

    companion object {
        /**
         * The cap of saved pairings by the role of this phone (`manage-saved-connections`): a
         * parent device keeps 5 baby devices, a baby device as many parent devices as the core's
         * hub saves ([maxSavedParentLinks]), so the two cannot drift. Growing a cap only adds empty
         * slots; the files of existing slots stay.
         */
        val CAPS = RoleCaps(ConnectionCap(5), ConnectionCap(maxSavedParentLinks().toInt()))

        fun capOf(role: Role): Int = CAPS[role].count

        /** The file-name suffix of slot [n] (1-based): none for the first, "-2", "-3", ... */
        fun slotSuffix(n: Int): String = if (n == 1) "" else "-$n"
    }
}

/** The local calendar day a connection was last used, as an epoch day (`last-used-day`). */
object LastUsedDay {
    /** 2020-01-01: an earlier day is no real use of this app. */
    const val MIN = 18_262L

    private const val DAY_MS = 86_400_000L

    /** The local epoch day at [wallMs], with the zone's offset at that instant. */
    fun of(wallMs: Long, offsetMs: Long): Int = Math.floorDiv(wallMs + offsetMs, DAY_MS).toInt()

    /** [day] if it lies between 2020-01-01 and tomorrow (a clock set a day ahead), else null. */
    fun clamped(day: Int?, today: Int): Int? = day?.takeIf { it in MIN..(today + 1L) }
}

/**
 * The baby's tombstones (`parent-manager-role`): a removed parent device's pairing reduced to what
 * its `places_removed` answer needs (the PSK, the pinned parent secret, the mailbox set), kept
 * until the core reports the notice delivered or expired. At most [CAP] (the core's limit).
 */
interface TombstoneStore {
    /** The kept tombstones with their slot, in slot order; an unreadable record is skipped. */
    fun list(): List<Pair<Int, StoredPairing>>

    /** Keeps [removed] as a tombstone of [removedAtS] in a free slot; null at the cap. */
    fun keep(removed: StoredPairing, removedAtS: Long): Int?

    /** Deletes the record and its key. */
    fun purge(slot: Int)

    companion object {
        /** The core's `MAX_TOMBSTONES`. */
        const val CAP = 10

        /** Everything but the key material goes: no name, no manager flag, no TURN, no session. */
        internal fun reduced(removed: StoredPairing, removedAtS: Long) =
            StoredPairing(
                removed.pskB64url,
                removed.signalingUrls,
                removed.pairedBefore,
                parentSecretB64url = removed.parentSecretB64url,
                mailboxes = removed.mailboxes,
                removedAtS = removedAtS,
            )
    }
}

/** Sealed like any pairing: one file and one Keystore key per slot (guardrail 7.2). */
class SealedTombstoneStore(private val slots: List<PairingStore>) : TombstoneStore {
    init {
        require(slots.size == TombstoneStore.CAP) { "one slot per tombstone" }
    }

    @Synchronized
    override fun list(): List<Pair<Int, StoredPairing>> = slots.mapIndexedNotNull { i, s ->
        s.load()?.takeIf { it.removedAtS != null }?.let { i to it }
    }

    @Synchronized
    override fun keep(removed: StoredPairing, removedAtS: Long): Int? {
        val i = slots.indexOfFirst { !it.exists() }.takeIf { it >= 0 } ?: return null
        slots[i].save(TombstoneStore.reduced(removed, removedAtS))
        return i
    }

    @Synchronized
    override fun purge(slot: Int) {
        slots.getOrNull(slot)?.clear()
    }
}

/** Keeps tombstones in memory only; the default of tests and previews. */
class InMemoryTombstoneStore : TombstoneStore {
    private val kept = sortedMapOf<Int, StoredPairing>()

    @Synchronized override fun list() = kept.toList()

    @Synchronized
    override fun keep(removed: StoredPairing, removedAtS: Long): Int? {
        val i = (0 until TombstoneStore.CAP).firstOrNull { it !in kept } ?: return null
        kept[i] = TombstoneStore.reduced(removed, removedAtS)
        return i
    }

    @Synchronized
    override fun purge(slot: Int) {
        kept.remove(slot)
    }
}

/**
 * Parent: the "this device was removed" card survives a restart until the user taps OK
 * (`parent-manager-role`). A bare flag: no device name, no pairing id.
 */
interface RemovedMarker {
    fun isSet(): Boolean

    fun set()

    fun clear()

    /** Kept in memory only (tests). */
    class InMemory : RemovedMarker {
        @Volatile private var on = false

        override fun isSet() = on

        override fun set() {
            on = true
        }

        override fun clear() {
            on = false
        }
    }

    /** One empty file in [dir] (the no-backup dir, so a restore never shows a stale card). */
    class Files(dir: File) : RemovedMarker {
        private val file = File(dir, "removed-notice")

        override fun isSet() = file.exists()

        override fun set() {
            file.writeText("")
        }

        override fun clear() {
            file.delete()
        }
    }
}
