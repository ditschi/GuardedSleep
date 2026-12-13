package org.guardedsleep.app.link

import java.security.SecureRandom
import org.guardedsleep.app.config.AppDefaults
import org.guardedsleep.app.config.DebugOptions
import org.guardedsleep.app.config.PublicLists
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.net.hostOf
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.platform.BuildConfig
import org.guardedsleep.app.ui.model.NoiseChoices
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.ParentSecret
import uniffi.guardedsleep_core.Role as CoreRole
import uniffi.guardedsleep_core.defaultLinkConfig
import uniffi.guardedsleep_core.filterOnlyLocal

/** The project server's host as the core's `only_local` rule compares it. */
internal val PROJECT_HOST: String = PublicLists.projectServer.host.lowercase()

/** Whether a mailbox URL names the project server. */
internal fun isProjectHost(url: String): Boolean = hostOf(url)?.lowercase() == PROJECT_HOST

/** Length of the core CSPRNG seed (`LinkConfig.seed`). */
internal const val CORE_SEED_BYTES = 32

/** A fresh seed for every run: the core derives every nonce from it. */
internal fun SecureRandom.newCoreSeed() = ByteArray(CORE_SEED_BYTES).also(::nextBytes)

/** The URLs of a new invite: the core's `only_local` rule applied to the settings list. */
internal fun inviteUrls(s: SettingsState): List<String> {
    val set = PairingPayload.mailboxesFor(s.signalingUrls)
    val kept = if (s.onlyLocal) filterOnlyLocal(set, PROJECT_HOST) else set
    return kept.map { it.url }
}

/**
 * The core's view of a run: the settings, the pairing and a fresh seed (it derives every nonce).
 */
internal fun buildLinkConfig(
    spec: RunSpec,
    s: SettingsState,
    deviceName: String,
    seed: ByteArray,
): LinkConfig {
    val role = if (spec.role == Role.BABY) CoreRole.BABY else CoreRole.PARENT
    val pending = spec.pending
    val base = defaultLinkConfig(role, pending.psk, seed)
    val heartbeat =
        (DebugOptions.heartbeatMs ?: (s.heartbeatSeconds * 1000L)).coerceIn(5_000L, 15_000L)
    return base.copy(
        // A copy for the core, which takes it and wipes it; our own bytes stay with the run.
        pinnedParent = pending.parentSecret?.let { ParentSecret(it.copyOf()) },
        pinWindowUntilS = pending.pinUntilS?.toULong(),
        deviceName = deviceName,
        // The mailbox set comes from the pairing record only (owner decision 2026-11-07): the core
        // opens each entry at its own address and the baby also sends the set to the parent after
        // each verification. No fallback to settings or defaults.
        mailboxes = pending.mailboxes.mapNotNull { it.toInviteMailbox() },
        // With the switch on the core itself drops the project server's entries, from this set and
        // from every update.
        onlyLocal = s.onlyLocal,
        projectHost = PROJECT_HOST,
        allowDevLoopback = BuildConfig.DEBUG,
        manager = pending.manager,
        parentName = if (role == CoreRole.BABY) pending.parentName else "",
        // A tombstone seat of the baby hub: the core answers `places_removed` only, in its windows.
        removedAtS = pending.removedAtS?.toULong(),
        pairedBefore = spec.pairedBefore,
        connectedSinceStart = spec.connectedSinceStart,
        heartbeatIntervalMs = heartbeat.toULong(),
        alarmAfterMs = alarmAfterMs(heartbeat).toULong(),
        noiseThreshold = NoiseLimits.clamp(s.threshold),
        noiseHoldMs = (DebugOptions.noiseHoldMs ?: (s.holdSeconds * 1000L)).toULong(),
        audioTailMs = audioTailMsOf(s),
    )
}

/** The audio tail the core is told for [s]. */
internal fun audioTailMsOf(s: SettingsState): ULong =
    (maxOf(s.audioTailSeconds, NoiseChoices.MIN_TAIL_SECONDS) * 1000L).toULong()

/** The core rejects a link whose loss detection is not at least 20 s ahead of the alarm. */
private fun alarmAfterMs(heartbeatMs: Long): Long {
    val liveness = 2 * heartbeatMs + 5_000
    val alarmAfter = DebugOptions.alarmAfterMs ?: AppDefaults.ALARM_AFTER_MS
    return maxOf(alarmAfter, liveness + 20_000)
}

/**
 * The engine-wide part of the ICE configuration: the user-entered TURN. The debug launch entry
 * (`pending`) wins over the one saved in the settings. The STUN and relay TURN servers come per
 * attempt from the core.
 */
internal fun buildIceConfig(
    pending: TurnCredentials?,
    stored: TurnCredentials?,
    relayOnly: Boolean,
): IceConfig {
    val t = pending ?: stored
    return IceConfig(
        turnUrl = t?.url,
        turnUser = t?.username?.takeIf { it.isNotEmpty() },
        turnCredential = t?.credential?.takeIf { it.isNotEmpty() },
        relayOnly = relayOnly,
    )
}
