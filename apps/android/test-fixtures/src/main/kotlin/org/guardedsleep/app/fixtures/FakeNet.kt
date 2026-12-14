package org.guardedsleep.app.fixtures

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceCounters
import org.guardedsleep.app.media.IceServerEntry
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.StreamVolume
import org.guardedsleep.app.media.VolumeMemory
import org.guardedsleep.app.pairing.DefaultPairingMarker
import org.guardedsleep.app.pairing.ForgetMarker
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.signaling.SignalingFrame
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
import org.guardedsleep.app.silence.SilenceGateway
import org.guardedsleep.app.ui.model.Role
import org.json.JSONArray
import org.json.JSONObject
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.IceCandidate
import uniffi.guardedsleep_core.LinkAction

/** Ids, tokens and fingerprints are counted or seeded, so a failing run replays the same way. */
class FakeIds(seed: Long) {
    private val counter = AtomicInteger()
    private val random = java.util.Random(seed)

    fun nextClientId(): String = "c%07d".format(counter.incrementAndGet())

    fun nextToken(): String = "t${counter.incrementAndGet()}"

    @Synchronized
    fun nextFingerprint(): String =
        (0 until 32).joinToString(":") { "%02X".format(random.nextInt(256)) }
}

/** The in-memory signaling relay (the v3 server protocol): rooms of members, delivered in order. */
class FakeRelay(private val net: FakeNet) {
    private val lock = Any()
    private val members = LinkedHashMap<String, Pair<String, FakeTransport>>() // clientId -> role
    private val rooms = HashMap<String, MutableList<String>>()

    /** A relay `ice_servers` frame sent to each member right after the welcome. */
    @Volatile var iceFrame: String? = null

    /** While true the relay answers a hello with the protocol-not-supported error. */
    @Volatile var rejectProtocol = false

    private fun join(t: FakeTransport, role: String, room: String) {
        val id = net.ids.nextClientId()
        members[id] = role to t
        t.clientId = id
        t.room = room
        rooms.getOrPut(room) { mutableListOf() } += id
        t.deliver(
            JSONObject().put("type", "welcome").put("clientId", id).put("roomId", room).toString()
        )
        iceFrame?.let { t.deliver(it) }
        broadcastMembers(room)
    }

    fun leave(t: FakeTransport) =
        synchronized(lock) {
            val id = t.clientId ?: return@synchronized
            members.remove(id)
            t.room?.let { r ->
                rooms[r]?.remove(id)
                broadcastMembers(r)
            }
        }

    private fun broadcastMembers(room: String) {
        val ids = rooms[room].orEmpty()
        val peers = JSONArray()
        ids.forEach { peers.put(JSONObject().put("clientId", it).put("role", members[it]!!.first)) }
        val msg = JSONObject().put("type", "members").put("peers", peers).toString()
        ids.forEach { members[it]!!.second.deliver(msg) }
    }

    fun handle(from: FakeTransport, text: String) =
        synchronized(lock) {
            val o = JSONObject(text)
            when (o.getString("type")) {
                "hello" ->
                    if (rejectProtocol)
                        from.deliver(
                            """{"type":"error","code":"UNSUPPORTED_PROTOCOL","message":"test"}"""
                        )
                    else join(from, o.getString("role"), o.getString("roomId"))
                "ping" -> from.deliver("""{"type":"pong"}""")
                "signal" -> {
                    val to = o.optString("to", "")
                    val msg =
                        JSONObject()
                            .put("type", "signal")
                            .put("from", from.clientId)
                            .put("payload", o.get("payload"))
                            .toString()
                    rooms[from.room]
                        .orEmpty()
                        .filter { it != from.clientId && (to.isEmpty() || it == to) }
                        .forEach { members[it]!!.second.deliver(msg) }
                }
            }
        }
}

/** The fake network: the relay, and the WebRTC connections that two fake attempts make. */
class FakeNet(private val scheduler: ManualScheduler, seed: Long = DEFAULT_SEED) {
    val ids = FakeIds(seed)
    val relay = FakeRelay(this)
    private val offers = ConcurrentHashMap<String, FakeAttempt>()
    private val answerers = ConcurrentHashMap<String, FakeAttempt>()

    /** Sees every DataChannel text before it is delivered (on the sender's thread). */
    @Volatile var onSend: ((text: String) -> Unit)? = null
    /** Every frame the network carried, signaling and data channel, in order (privacy checks). */
    val carried = CopyOnWriteArrayList<String>()
    val attemptsCreated = AtomicInteger()

    /** Every `iceStats` call of every attempt (the runner polls both roles). */
    val iceStatsPolls = AtomicInteger()
    /** The ICE list of every attempt the cores asked the media engine for. */
    val attemptIce = CopyOnWriteArrayList<List<IceServerEntry>>()
    /** Every address a mailbox socket was opened at. */
    val openedUrls = CopyOnWriteArrayList<String>()
    /** Every `setSpeakerOnly` call of a media engine: (engine is the baby's, value). */
    val speakerOnlyCalls = CopyOnWriteArrayList<Pair<Boolean, Boolean>>()
    /** Every `setPlaybackGainPct` call of a media engine: (engine is the baby's, percent). */
    val gainCalls = CopyOnWriteArrayList<Pair<Boolean, Int>>()
    val liveAttempts = CopyOnWriteArrayList<FakeAttempt>()
    val fakeAttempts = CopyOnWriteArrayList<FakeAttempt>()
    /** Every media engine the controllers built, in order. */
    val medias = CopyOnWriteArrayList<FakeMedia>()

    /** While true no new connection is made (a long outage); see [breakAll]. */
    @Volatile var outage = false

    /** Devices without a network: no connection to them is made (see [breakAll]). */
    val deviceOffline: MutableSet<Role> = ConcurrentHashMap.newKeySet()

    /** Delivery is a task on the virtual scheduler, in order, at the current time. */
    fun later(block: () -> Unit) = scheduler.post(block)

    fun registerOffer(token: String, a: FakeAttempt) {
        offers[token] = a
    }

    fun registerAnswerer(token: String, a: FakeAttempt) {
        answerers[token] = a
    }

    fun connect(token: String) {
        if (outage || deviceOffline.isNotEmpty()) return
        val offerer = offers[token]
        val answerer = answerers[token]
        if (offerer == null || answerer == null) return
        offerer.peer = answerer
        answerer.peer = offerer
        listOf(offerer to answerer, answerer to offerer).forEach { (a, other) ->
            liveAttempts += a
            later {
                a.listener.onConnectionState("connected")
                a.listener.onDtlsFingerprint(other.fpValue)
                a.listener.onDataOpen()
            }
        }
    }

    /** Both ends of every live connection fail, like a Wi-Fi outage. */
    fun breakAll() {
        liveAttempts.forEach { a ->
            later {
                a.listener.onDataClosed()
                a.listener.onConnectionState("failed")
            }
        }
        liveAttempts.clear()
    }
}

class FakeTransport(val net: FakeNet, val listener: SignalingListener) : SignalingTransport {
    var clientId: String? = null
    var room: String? = null
    @Volatile var closed = false

    fun deliver(text: String) = net.later { if (!closed) listener.onMessage(SignalingFrame(text)) }

    override fun open() = net.later { if (!closed) listener.onOpened() }

    override fun send(frame: SignalingFrame): Boolean {
        net.carried += frame.text
        net.later { if (!closed) net.relay.handle(this, frame.text) }
        return true
    }

    override fun close() {
        closed = true
        net.relay.leave(this)
    }
}

class FakeAttempt(val net: FakeNet, val listener: AttemptListener, val baby: Boolean) :
    AttemptPort {
    var token: String? = null
    /** Every `setSending` call in order (the baby's per-link audio gate under a hub). */
    val sending = java.util.concurrent.CopyOnWriteArrayList<Boolean>()

    override fun setSending(enabled: Boolean, ownsTrack: Boolean) {
        sending += enabled
    }

    override fun iceStats(callback: (IceCounters?) -> Unit) {
        net.iceStatsPolls.incrementAndGet()
        callback(null)
    }

    val fpValue = net.ids.nextFingerprint()
    val fingerprint = "a=fingerprint:sha-256 $fpValue"
    var peer: FakeAttempt? = null
    @Volatile var closed = false

    override fun createOffer() {
        token = net.ids.nextToken()
        net.registerOffer(token!!, this)
        val sdp =
            "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=recvonly\r\n$fingerprint\r\na=gs-token:$token\r\n"
        net.later { listener.onLocalDescription("offer", sdp) }
    }

    override fun setRemoteDescription(type: String, sdp: String) {
        val t = Regex("a=gs-token:(\\S+)").find(sdp)!!.groupValues[1]
        token = t
        if (type == "offer") net.registerAnswerer(t, this) else net.connect(t)
    }

    override fun createAnswer() {
        val sdp =
            "v=0\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=recvonly\r\nm=audio 9 UDP/TLS/RTP/SAVPF 111\r\na=sendonly\r\n$fingerprint\r\na=gs-token:$token\r\n"
        net.later { listener.onLocalDescription("answer", sdp) }
    }

    override fun addRemoteIce(candidate: IceCandidate) = Unit

    override fun sendData(text: String): Boolean {
        net.carried += text
        net.onSend?.invoke(text)
        val p = peer ?: return false
        if (closed) return false
        net.later { if (!p.closed) p.listener.onDataMessage(text) }
        return true
    }

    override fun inboundAudioStats(callback: (InboundAudioStats?) -> Unit) = callback(null)

    val talkMic = CopyOnWriteArrayList<Boolean>()

    override fun setTalkMic(attached: Boolean): Boolean {
        talkMic += attached
        return true
    }

    override fun close() {
        closed = true
        peer?.let { p -> net.later { if (!p.closed) p.listener.onDataClosed() } }
        net.liveAttempts.remove(this)
    }
}

class FakeMedia(val net: FakeNet, val baby: Boolean) : MediaEngine {
    val mic = CopyOnWriteArrayList<Boolean>()
    val probeTones = CopyOnWriteArrayList<LinkAction.ProbeTone>()

    /** Every `setPlaybackMuted` call in order; the first one is the state the engine starts in. */
    val muteCalls = CopyOnWriteArrayList<Boolean>()

    init {
        net.medias += this
    }

    /** What the microphone hears next ([TestPhones.injectNoise] sets it); null is silence. */
    @Volatile var micRms: Double? = null

    /** What the parent's playback measures of the baby's audio ([TestPhones.injectNoise]). */
    @Volatile var remoteRms: Double? = null

    /** Acceptance phones set this: the baby can play a talk (else the baby is muted). */
    @Volatile var canPlayTalk = false

    /** An alarm stream that takes any level, once [canPlayTalk] is set. */
    override fun talkVolume(): AlarmVolume? =
        if (!baby || !canPlayTalk) null
        else
            AlarmVolume(
                object : StreamVolume {
                    override val max = 15
                    override val fixed = false
                    override var index = 3
                },
                object : VolumeMemory {
                    private var saved: Pair<Int, Int>? = null

                    override fun save(previous: Int, set: Int) {
                        saved = previous to set
                    }

                    override fun load() = saved

                    override fun clear() {
                        saved = null
                    }
                },
            )

    override fun createAttempt(
        offerer: Boolean,
        listener: AttemptListener,
        iceServers: List<IceServerEntry>,
    ): AttemptPort {
        net.attemptIce += iceServers
        net.attemptsCreated.incrementAndGet()
        return FakeAttempt(net, listener, baby).also { net.fakeAttempts += it }
    }

    override fun setMicEnabled(enabled: Boolean) {
        mic += enabled
    }

    override fun startProbeTone(tone: LinkAction.ProbeTone) {
        probeTones += tone
    }

    override fun setPlaybackMuted(muted: Boolean) {
        muteCalls += muted
    }

    override fun setPlaybackGainPct(pct: Int) {
        net.gainCalls += baby to pct
    }

    override fun setSpeakerOnly(speakerOnly: Boolean) {
        net.speakerOnlyCalls += baby to speakerOnly
    }

    override fun drainMicRms(): Double? = micRms

    override fun drainRemoteRms(): Double? = remoteRms

    override fun release() = Unit
}

/** What a baby phone reports besides its quiet rule, in contract-level words (no binding types). */
data class BabyDevice(
    val ringer: RingerMode = RingerMode.NORMAL,
    val doNotDisturbTotal: Boolean = false,
    val nextAlarmMin: Int? = null,
) {
    enum class RingerMode {
        NORMAL,
        VIBRATE,
        UNKNOWN,
    }
}

class FakeSilence : SilenceGateway {
    var active = false

    /** False: the phone has no Do Not Disturb access, so quiet mode can never turn on. */
    var access = true

    override fun hasAccess() = access

    override fun activate(): Boolean {
        active = access
        return access
    }

    override fun deactivate() {
        active = false
    }

    override fun restoreLeftover() = false

    /** What the device reports besides the quiet rule: ringer, Do Not Disturb, next alarm. */
    var device = BabyDevice()

    /** False: the platform cannot read the device state, so the baby has no status to report. */
    var statusAvailable = true

    override fun readDeviceStatus(): DeviceStatus {
        check(statusAvailable) { "no platform status" }
        return deviceStatus()
    }

    private fun deviceStatus() =
        DeviceStatus(
            80u,
            true,
            when (device.ringer) {
                BabyDevice.RingerMode.NORMAL -> uniffi.guardedsleep_core.Ringer.NORMAL
                BabyDevice.RingerMode.VIBRATE -> uniffi.guardedsleep_core.Ringer.VIBRATE
                BabyDevice.RingerMode.UNKNOWN -> uniffi.guardedsleep_core.Ringer.UNKNOWN
            },
            if (device.doNotDisturbTotal) uniffi.guardedsleep_core.Dnd.TOTAL
            else uniffi.guardedsleep_core.Dnd.OFF,
            true,
            access,
            active,
            device.nextAlarmMin?.toUInt(),
            null,
            null,
            null,
            null,
            emptyList(),
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
        )
}

/** Where the pairing slots live, for which role, and how many slots each role has ([caps]). */
data class PairingSlotsAt(
    val dir: java.io.File,
    val role: Role,
    val caps: org.guardedsleep.app.ui.model.RoleCaps = RolePairings.CAPS,
)

/**
 * All slots of each role in [at]; [cipher] seals the slot of its role, the other one uses a fake.
 */
fun rolePairings(
    at: PairingSlotsAt,
    cipher: PairingCipher = FakeCipher(),
    legacy: PairingStore? = null,
    defaults: DefaultPairingMarker = DefaultPairingMarker.InMemory(),
    ciphers: MutableMap<String, PairingCipher>? = null,
    forgetMarker: ForgetMarker = ForgetMarker.InMemory(),
): RolePairings {
    val (dir, role, caps) = at
    return RolePairings(
        Role.entries.associateWith {
            (1..caps[it].count).map(RolePairings::slotSuffix).map { suffix ->
                val file = "pairing-${it.name.lowercase()}$suffix.bin"
                val sealing = if (it == role && suffix.isEmpty()) cipher else FakeCipher()
                ciphers?.put(file, sealing)
                PairingStore(java.io.File(dir, file), sealing)
            }
        },
        legacy,
        defaults,
        caps,
        forgetMarker,
        // Files in the phone's folder, so they survive a restart of the unit like on the phone.
        tombstones =
            org.guardedsleep.app.pairing.SealedTombstoneStore(
                (0 until org.guardedsleep.app.pairing.TombstoneStore.CAP).map {
                    PairingStore(java.io.File(dir, "tombstone-$it.bin"), FakeCipher())
                }
            ),
        removedMarker = org.guardedsleep.app.pairing.RemovedMarker.Files(dir),
    )
}

private const val DEFAULT_SEED = 0x6e65_7400L
