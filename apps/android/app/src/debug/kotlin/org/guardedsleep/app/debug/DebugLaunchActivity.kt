package org.guardedsleep.app.debug

import android.annotation.SuppressLint
import android.app.Activity
import android.os.Bundle
import org.guardedsleep.app.config.DebugKnobs
import org.guardedsleep.app.config.DebugOptions
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.graph
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.Role

/**
 * Starts monitoring as if the phones were paired, for the emulator gate. Extras: role
 * (baby|parent), psk_b64url, psk2_b64url (baby only: a second parent pairing in slot 2, for the
 * three-device gate phase AC-13), psk_more_b64url (baby only: a comma separated list of up to 4
 * more parent pairings for slots 2 to 5, so the baby holds 5 saved parents; not together with
 * psk2_b64url), signal_urls (comma separated), turn_url/turn_user/turn_pass, relay_only,
 * auto_listen, heartbeat_interval_ms, alarm_after_ms, noise_hold_ms, talk_volume,
 * adapt_start_volume (true|false: the parent's "Adapt start volume to surroundings", set before the
 * service starts; AC-14), inject_fallback (default true; false: the baby's level never falls back
 * to the injected cry, see `DebugOptions.injectFallback`). With only `relay_only` set (no role, psk
 * or signal_urls) it changes that one knob and does nothing else: the UI journey (AC-12) pairs
 * through the real screens and needs relay-only media on emulators. Protected by the DUMP
 * permission (adb shell only). The PSK is read from the extras and never logged.
 */
// Debug-only trampoline that finishes in onCreate and never shows a window, so the splash-screen
// advice does not apply.
@SuppressLint("CustomSplashScreen")
class DebugLaunchActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val e = intent.extras
        if (e != null && isRelayOnlyToggle(e)) {
            DebugOptions.setRelayOnly(
                e.getString("relay_only")?.toBooleanStrictOrNull() ?: e.getBoolean("relay_only")
            )
            finish()
            return
        }
        val launch = e?.let(::parseLaunch)
        if (launch == null) {
            PocLog.event("failed", "reason" to "debug_launch_extras")
            finish()
            return
        }
        DebugOptions.set(launch.knobs)
        startMonitoring(launch)
        finish()
    }

    private fun isRelayOnlyToggle(e: Bundle): Boolean =
        e.containsKey("relay_only") &&
            listOf("role", "psk_b64url", "signal_urls").none(e::containsKey)

    /** A pairing record to start from; [talkVolumePct] is the baby's talk-back level, if given. */
    private class Launch(
        val role: Role,
        val psk: String,
        val urls: List<String>,
        val morePsks: List<String>,
        val turn: TurnCredentials?,
        val knobs: DebugKnobs,
        val talkVolumePct: Int?,
        val adaptStartVolume: Boolean?,
    )

    private fun parseLaunch(e: Bundle): Launch? {
        val role = parseRole(e) ?: return null
        val psk = e.getString("psk_b64url")?.takeIf { it.isNotBlank() } ?: return null
        val urls = parseUrls(e)
        if (urls.isEmpty() || PairingPayload.decodePsk(psk)?.size != 32) return null
        val morePsks = parseMorePsks(e, role) ?: return null
        return Launch(
            role = role,
            psk = psk,
            urls = urls,
            morePsks = morePsks,
            turn = parseTurn(e),
            knobs = parseKnobs(e),
            talkVolumePct = parseTalkVolume(e),
            adaptStartVolume = parseAdapt(e),
        )
    }

    /**
     * Baby only: psk2_b64url (slot 2) or psk_more_b64url (slots 2 to 5); null rejects the launch.
     */
    private fun parseMorePsks(e: Bundle, role: Role): List<String>? {
        if (role != Role.BABY) return emptyList()
        val psk2 = e.getString("psk2_b64url")?.takeIf { it.isNotBlank() }
        val more =
            e.getString("psk_more_b64url")
                ?.split(',')
                ?.map { it.trim() }
                ?.filter { it.isNotEmpty() }
                .orEmpty()
        if (psk2 != null && more.isNotEmpty()) return null
        val all = listOfNotNull(psk2) + more
        if (all.size > MAX_MORE_PSKS || all.any { PairingPayload.decodePsk(it)?.size != 32 }) {
            return null
        }
        return all
    }

    private fun parseRole(e: Bundle): Role? =
        when (e.getString("role")) {
            "baby" -> Role.BABY
            "parent" -> Role.PARENT
            else -> null
        }

    private fun parseUrls(e: Bundle): List<String> =
        e.getString("signal_urls")
            ?.split(',')
            ?.map { it.trim() }
            ?.filter { it.isNotEmpty() }
            .orEmpty()

    private fun parseTurn(e: Bundle): TurnCredentials? {
        val url = e.getString("turn_url")?.takeIf { it.isNotBlank() } ?: return null
        return TurnCredentials(
            url,
            e.getString("turn_user").orEmpty(),
            e.getString("turn_pass").orEmpty(),
        )
    }

    private fun parseKnobs(e: Bundle): DebugKnobs {
        fun long(key: String) =
            e.getString(key)?.toLongOrNull() ?: e.getLong(key, 0L).takeIf { it > 0 }
        fun bool(key: String, default: Boolean = false) =
            e.getString(key)?.toBooleanStrictOrNull() ?: e.getBoolean(key, default)
        return DebugKnobs(
            bool("relay_only"),
            bool("auto_listen"),
            long("heartbeat_interval_ms"),
            long("alarm_after_ms"),
            long("noise_hold_ms"),
            bool("inject_fallback", default = true),
        )
    }

    private fun parseAdapt(e: Bundle): Boolean? =
        e.getString("adapt_start_volume")?.toBooleanStrictOrNull()

    /** A percent or low|medium|high (10, 50, 70 percent). */
    private fun parseTalkVolume(e: Bundle): Int? {
        val v = e.getString("talk_volume") ?: return null
        return when (v.lowercase()) {
            "low" -> 10
            "medium" -> 50
            "high" -> 70
            else -> v.toIntOrNull()
        }
    }

    private fun startMonitoring(launch: Launch) {
        val graph = graph()
        val controller = graph.controller
        // Baby only: the talk-back level of the gate's talk scenario.
        launch.talkVolumePct?.let { pct ->
            controller.updateSettings { it.copy(talkVolumePct = pct) }
        }
        // The service reads the setting when it picks its foreground type: set it first.
        launch.adaptStartVolume?.let { controller.setAdaptStartVolume(it) }
        controller.stopMonitoring()
        controller.chooseRole(launch.role)
        controller.completePermissionsIntro()
        // The mailbox set of the record, as an invite would have put it there: the core opens
        // nothing that the record does not hold.
        graph.pairings[launch.role].save(
            StoredPairing(
                launch.psk,
                launch.urls,
                pairedBefore = false,
                turn = launch.turn,
                mailboxes = storedMailboxesFor(launch.urls),
            )
        )
        // The baby keeps one pairing per parent device: each further PSK goes into the next free
        // slot, the same store calls as the first.
        for (extra in launch.morePsks) {
            val id = graph.pairings.freeId(launch.role) ?: break
            graph.pairings
                .store(launch.role, id)
                .save(
                    StoredPairing(
                        extra,
                        launch.urls,
                        pairedBefore = false,
                        turn = launch.turn,
                        mailboxes = storedMailboxesFor(launch.urls),
                    )
                )
        }
        controller.startMonitoring()
    }

    private companion object {
        /** The baby holds 5 parent pairings: the one in psk_b64url plus at most 4 more. */
        const val MAX_MORE_PSKS = 4
    }
}
