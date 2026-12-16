package org.guardedsleep.app.settings

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.core.stringSetPreferencesKey
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.config.AppDefaults
import org.guardedsleep.app.config.PublicLists
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.ui.model.AlarmTones
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.NightOverride
import org.guardedsleep.app.ui.model.NightSchedule
import org.guardedsleep.app.ui.model.NoiseChoices
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkVolumeSteps
import org.guardedsleep.app.ui.model.Theme

/**
 * Do Not Disturb state this app switched on, persisted so a crash can be undone at the next start.
 */
data class SilenceMarker(
    val active: Boolean = false,
    val ruleId: String? = null,
    val previousFilter: Int? = null,
)

/**
 * Everything that survives a process restart and is not secret (pairing material is in
 * PairingStore).
 */
/** The per-role values of a role that is not the session role (see [PersistedState.parked]). */
data class RoleLocal(
    val peerName: String? = null,
    val pauseUntilWallMs: Long? = null,
    val lastTestWallMs: Long? = null,
    val pairingId: String? = null,
    val pauseNoiseSeen: Boolean = false,
    val softWindowUntilWallMs: Long? = null,
)

/**
 * "Keep Bluetooth" (`parent-alerts` "Readiness warning for a Bluetooth output"): the devices whose
 * readiness warning the parent dismissed, as salted SHA-256 of the device address. The salt is
 * generated once and stays on the device; neither the address nor the name is stored.
 */
data class KeptBluetooth(val salt: String? = null, val hashes: Set<String> = emptySet())

data class PersistedState(
    val settings: SettingsState,
    /** The session role: what the app runs as now (MonitorService resumes it while monitoring). */
    val role: Role? = null,
    /** The default role: what a cold start opens in; null while no role is paired. */
    val defaultRole: Role? = null,
    /**
     * The role this device ran as last (kept by [SettingsRepository.update] whenever [role] is
     * set): Settings shows its rows while a start without a start mode has no session role yet.
     */
    val lastRole: Role? = null,
    val onboardingDone: Boolean = false,
    /** The first-start permission screen was left (`device-setup` "Permissions on first start"). */
    val permissionsIntroDone: Boolean = false,
    /** "Monitoring is on": the parent service resumes it, the baby offers "Tap to resume". */
    val monitoringActive: Boolean = false,
    // peerName, pauseUntilWallMs and lastTestWallMs belong to the session role. The repository
    // moves them to [parked] and back when `role` changes, and persists each under its role.
    val peerName: String? = null,
    /** Pause end as wall clock; converted to the monotonic clock when a run starts. */
    val pauseUntilWallMs: Long? = null,
    /**
     * Loud noise was reported during the stored pause: the pause shows it again after a restart.
     */
    val pauseNoiseSeen: Boolean = false,
    val lastTestWallMs: Long? = null,
    /** End of the open soft alert window as wall clock; restored into a new run (parent only). */
    val softWindowUntilWallMs: Long? = null,
    /**
     * The saved pairing this session uses (a local id, not secret): chosen by the user, kept while
     * monitoring so a restart resumes the same one, cleared when monitoring stops. Null means the
     * default pairing.
     */
    val pairingId: String? = null,
    /** The per-role values of the roles other than [role] (set by the repository only). */
    val parked: Map<Role, RoleLocal> = emptyMap(),
    val silence: SilenceMarker = SilenceMarker(),
    val keptBluetooth: KeptBluetooth = KeptBluetooth(),
) {
    internal fun local() =
        RoleLocal(
            peerName,
            pauseUntilWallMs,
            lastTestWallMs,
            pairingId,
            pauseNoiseSeen,
            softWindowUntilWallMs,
        )
}

/**
 * DataStore-backed preferences with an in-memory mirror: reads are synchronous, writes are applied
 * immediately and persisted in the background.
 */
class SettingsRepository(
    private val store: DataStore<Preferences>,
    private val scope: CoroutineScope,
    /** Receives a legacy plain `turn_url` once; null in tests that do not care. */
    private val turnStore: TurnStore? = null,
) {
    private val state =
        MutableStateFlow(
            runBlocking {
                migrateLegacyTurn()
                migrateAlertStyle()
                read(store.data.first())
            }
        )

    val flow: StateFlow<PersistedState> = state

    val current: PersistedState
        get() = state.value

    fun update(transform: (PersistedState) -> PersistedState) {
        val next = state.updateAndGet {
            switchRoleLocals(it, transform(it)).let { n -> n.copy(lastRole = n.role ?: n.lastRole) }
        }
        scope.launch { store.edit { write(it, next) } }
    }

    /**
     * A role change swaps the per-role values: the old role's go to `parked`, the new role's come
     * back. Callers copy `role` without touching the three fields.
     */
    private fun switchRoleLocals(prev: PersistedState, next: PersistedState): PersistedState {
        if (prev.role == next.role) return next
        val parked = next.parked.toMutableMap()
        prev.role?.let { parked[it] = prev.local() }
        val incoming = next.role?.let { parked.remove(it) } ?: RoleLocal()
        return next.copy(
            peerName = incoming.peerName,
            pauseUntilWallMs = incoming.pauseUntilWallMs,
            pauseNoiseSeen = incoming.pauseNoiseSeen,
            softWindowUntilWallMs = incoming.softWindowUntilWallMs,
            lastTestWallMs = incoming.lastTestWallMs,
            pairingId = incoming.pairingId,
            parked = parked,
        )
    }

    private inline fun <T> MutableStateFlow<T>.updateAndGet(f: (T) -> T): T {
        var result: T
        while (true) {
            val prev = value
            result = f(prev)
            if (compareAndSet(prev, result)) return result
        }
    }

    /** Moves the pre-TURN-credentials `turn_url` preference into the sealed store, once. */
    private suspend fun migrateLegacyTurn() {
        val legacy = store.data.first()[TURN] ?: return
        val turnStore = turnStore ?: return
        val kept = runCatching {
            if (turnStore.load() == null && legacy.isNotBlank()) {
                turnStore.save(TurnCredentials(legacy, "", ""))
            }
        }
            .isSuccess
        // A failed move keeps the key, so the next start retries.
        if (kept) store.edit { it.remove(TURN) }
    }

    /**
     * The old alert style and escalation delay become a preset once (`rework-noise-alerting` design
     * D7): Sound is Sound and vibration, Vibrate only is the preset Vibrate only (its risky warning
     * still shows once). Vibrate only with a delay (1, 2 or 5 minutes) is the preset Vibrate first,
     * sound after 1 minute (owner, 2026-12-06); the delay key is dropped. A setting the user
     * already chose under the new model wins.
     */
    private suspend fun migrateAlertStyle() {
        val p = store.data.first()
        val style = p[ALERT_STYLE]
        if (style == null && p[DISCREET_ESCALATION] == null) return
        store.edit {
            if (it[ALERT_SETTING] == null) {
                val setting =
                    if (style == DISCREET_STYLE) {
                        val delayed = p[DISCREET_ESCALATION] in DELAYED_ESCALATIONS
                        AlertSettingUi(
                            ChannelPlanUi(true, 0),
                            ChannelPlanUi(delayed, if (delayed) 60_000 else 0),
                        )
                    } else {
                        AlertSettingUi.SOUND_AND_VIBRATION
                    }
                it[ALERT_SETTING] = AlertSettingCodec.encode(setting)
            }
            it.remove(ALERT_STYLE)
            it.remove(DISCREET_ESCALATION)
        }
    }

    /** A stored enum name, or null when absent or from an unknown (older or newer) version. */
    private inline fun <reified E : Enum<E>> enumOrNull(name: String?): E? = name?.let { n ->
        runCatching { enumValueOf<E>(n) }.getOrNull()
    }

    private fun readNightOverride(p: Preferences): NightOverride? =
        p[NIGHT_OVERRIDE_UNTIL]?.let { until ->
            NightOverride(p[NIGHT_OVERRIDE_ON] ?: false, until)
        }

    private fun readDefaultRole(p: Preferences, role: Role?): Role? =
        when (val d = p[DEFAULT_ROLE]) {
            null -> role
            ASK -> null
            else -> enumOrNull<Role>(d)
        }

    /** A stored tail below the core's minimum is raised to it. */
    private fun readAudioTail(p: Preferences, default: Int): Int =
        maxOf(p[AUDIO_TAIL] ?: default, NoiseChoices.MIN_TAIL_SECONDS)

    private val projectHost: String = PublicLists.projectServer.host

    private fun readSettings(p: Preferences): SettingsState {
        val defaults =
            SettingsState(signalingUrls = AppDefaults.signalingUrls, projectHost = projectHost)
        return SettingsState(
            theme = enumOrNull<Theme>(p[THEME]) ?: defaults.theme,
            language = p[LANGUAGE],
            threshold = p[THRESHOLD] ?: defaults.threshold,
            holdSeconds = p[HOLD] ?: defaults.holdSeconds,
            windowSeconds = p[WINDOW] ?: defaults.windowSeconds,
            audioTailSeconds = readAudioTail(p, defaults.audioTailSeconds),
            alertOutput = enumOrNull<AlertOutput>(p[OUTPUT]) ?: defaults.alertOutput,
            defaultAlertSetting =
                AlertSettingCodec.decode(p[ALERT_SETTING]) ?: defaults.defaultAlertSetting,
            acknowledgedRiskyWarnings = AlertSettingCodec.decodeAll(p[ACKNOWLEDGED_WARNINGS]),
            alertGainPct = p[GAIN] ?: defaults.alertGainPct,
            softAlertEnabled = p[SOFT_ENABLED] ?: defaults.softAlertEnabled,
            alertWearables = p[ALERT_WEARABLES] ?: defaults.alertWearables,
            softAlertWindowMin = p[SOFT_WINDOW_MIN] ?: defaults.softAlertWindowMin,
            adaptStartVolume = p[ADAPT_VOLUME] ?: defaults.adaptStartVolume,
            adaptOfferDismissed = p[ADAPT_OFFER_DISMISSED] ?: defaults.adaptOfferDismissed,
            silenceWhileMonitoring = p[SILENCE] ?: defaults.silenceWhileMonitoring,
            advancedEnabled = p[ADVANCED] ?: defaults.advancedEnabled,
            signalingUrls =
                p[URLS]?.split('\n')?.filter { it.isNotBlank() } ?: defaults.signalingUrls,
            onlyLocal = p[ONLY_LOCAL] ?: defaults.onlyLocal,
            projectHost = projectHost,
            heartbeatSeconds = p[HEARTBEAT] ?: defaults.heartbeatSeconds,
            talkBackEnabled = p[TALK_ENABLED] ?: defaults.talkBackEnabled,
            talkVolumePct =
                p[TALK_VOLUME_PCT]?.let { TalkVolumeSteps.snap(it) } ?: defaults.talkVolumePct,
            talkChime = p[TALK_CHIME] ?: defaults.talkChime,
            flashEnabled = p[FLASH] ?: defaults.flashEnabled,
            deviceName = p[DEVICE_NAME] ?: defaults.deviceName,
            talkCoachSeen = p[TALK_COACH] ?: defaults.talkCoachSeen,
            // Unknown or missing is the default tone. No core call here: the repository is
            // built at app start, where the JVM tests of the app module have no native
            // library; the sound is resolved through the core when it plays.
            connectionAlarmTone = AlarmTones.parse(p[ALARM_TONE]),
            nightMode = enumOrNull<NightMode>(p[NIGHT_MODE]) ?: defaults.nightMode,
            nightFromMinute =
                NightSchedule.normalizeMinute(
                    p[NIGHT_FROM] ?: defaults.nightFromMinute,
                    defaults.nightFromMinute,
                ),
            nightToMinute =
                NightSchedule.normalizeMinute(
                    p[NIGHT_TO] ?: defaults.nightToMinute,
                    defaults.nightToMinute,
                ),
            nightOverride = readNightOverride(p),
        )
    }

    private fun read(p: Preferences): PersistedState {
        val settings = readSettings(p)
        val role = enumOrNull<Role>(p[ROLE])
        // Update from a single-role install: the stored role becomes the start mode, and its
        // unsuffixed per-role values become that role's. The next write stores the new layout.
        val defaultRole = readDefaultRole(p, role)
        fun local(r: Role) = readRoleLocal(p, role, r)
        val active = role?.let(::local) ?: RoleLocal()
        return PersistedState(
            settings = settings,
            role = role,
            defaultRole = defaultRole,
            // An update keeps the old single role as the last one.
            lastRole = enumOrNull<Role>(p[LAST_ROLE]) ?: role ?: defaultRole,
            onboardingDone = p[ONBOARDING] ?: false,
            permissionsIntroDone = p[PERMISSIONS_INTRO] ?: false,
            monitoringActive = p[MONITORING] ?: false,
            peerName = active.peerName,
            pauseUntilWallMs = active.pauseUntilWallMs,
            pauseNoiseSeen = active.pauseNoiseSeen,
            softWindowUntilWallMs = active.softWindowUntilWallMs,
            lastTestWallMs = active.lastTestWallMs,
            pairingId = active.pairingId,
            parked = Role.entries.filter { it != role }.associateWith(::local),
            silence = SilenceMarker(p[SILENCE_ACTIVE] ?: false, p[SILENCE_RULE], p[SILENCE_PREV]),
            keptBluetooth = KeptBluetooth(p[BT_SALT], p[BT_KEPT].orEmpty()),
        )
    }

    /** The per-role values of [r]; an update keeps the unsuffixed ones of the stored [role]. */
    private fun readRoleLocal(p: Preferences, role: Role?, r: Role) =
        RoleLocal(
            peerName = p[peerKey(r)] ?: PEER_NAME.takeIf { r == role }?.let { p[it] },
            pauseUntilWallMs = p[pauseKey(r)] ?: LEGACY_PAUSE.takeIf { r == role }?.let { p[it] },
            lastTestWallMs = p[lastTestKey(r)] ?: LAST_TEST.takeIf { r == role }?.let { p[it] },
            pairingId = p[pairingKey(r)],
            pauseNoiseSeen = p[pauseNoiseSeenKey(r)] ?: false,
            softWindowUntilWallMs = p[softWindowKey(r)],
        )

    private fun write(
        p: androidx.datastore.preferences.core.MutablePreferences,
        s: PersistedState,
    ) {
        fun <T> set(key: Preferences.Key<T>, v: T?) {
            if (v == null) p.remove(key) else p[key] = v
        }
        val c = s.settings
        set(THEME, c.theme.name)
        set(LANGUAGE, c.language)
        set(THRESHOLD, c.threshold)
        set(HOLD, c.holdSeconds)
        set(WINDOW, c.windowSeconds)
        set(AUDIO_TAIL, c.audioTailSeconds)
        set(OUTPUT, c.alertOutput.name)
        set(ALERT_SETTING, AlertSettingCodec.encode(c.defaultAlertSetting))
        set(ACKNOWLEDGED_WARNINGS, AlertSettingCodec.encodeAll(c.acknowledgedRiskyWarnings))
        set(GAIN, c.alertGainPct)
        set(SOFT_ENABLED, c.softAlertEnabled)
        set(ALERT_WEARABLES, c.alertWearables)
        set(SOFT_WINDOW_MIN, c.softAlertWindowMin)
        set(ADAPT_VOLUME, c.adaptStartVolume)
        set(ADAPT_OFFER_DISMISSED, c.adaptOfferDismissed)
        set(SILENCE, c.silenceWhileMonitoring)
        set(ADVANCED, c.advancedEnabled)
        set(URLS, c.signalingUrls.joinToString("\n"))
        set(ONLY_LOCAL, c.onlyLocal)
        set(HEARTBEAT, c.heartbeatSeconds)
        set(TALK_ENABLED, c.talkBackEnabled)
        set(TALK_VOLUME_PCT, TalkVolumeSteps.snap(c.talkVolumePct))
        set(TALK_CHIME, c.talkChime)
        set(FLASH, c.flashEnabled)
        set(DEVICE_NAME, c.deviceName)
        set(TALK_COACH, c.talkCoachSeen)
        set(ALARM_TONE, AlarmTones.normalize(c.connectionAlarmTone).value)
        set(NIGHT_MODE, c.nightMode.name)
        set(NIGHT_FROM, c.nightFromMinute)
        set(NIGHT_TO, c.nightToMinute)
        set(NIGHT_OVERRIDE_ON, c.nightOverride?.active)
        set(NIGHT_OVERRIDE_UNTIL, c.nightOverride?.untilWallMs)
        set(ROLE, s.role?.name)
        set(LAST_ROLE, s.lastRole?.name)
        set(ONBOARDING, s.onboardingDone)
        set(PERMISSIONS_INTRO, s.permissionsIntroDone)
        set(MONITORING, s.monitoringActive)
        set(DEFAULT_ROLE, s.defaultRole?.name ?: ASK)
        // The unsuffixed keys are the pre-roles layout; they are dropped once the new one is
        // stored.
        p.remove(PEER_NAME)
        p.remove(LEGACY_PAUSE)
        p.remove(LAST_TEST)
        val locals = s.parked + (s.role?.let { mapOf(it to s.local()) } ?: emptyMap())
        for (r in Role.entries) {
            val l = locals[r] ?: RoleLocal()
            set(peerKey(r), l.peerName)
            set(pauseKey(r), l.pauseUntilWallMs)
            set(pauseNoiseSeenKey(r), l.pauseNoiseSeen)
            set(softWindowKey(r), l.softWindowUntilWallMs)
            set(lastTestKey(r), l.lastTestWallMs)
            set(pairingKey(r), l.pairingId)
        }
        set(SILENCE_ACTIVE, s.silence.active)
        set(SILENCE_RULE, s.silence.ruleId)
        set(BT_SALT, s.keptBluetooth.salt)
        set(BT_KEPT, s.keptBluetooth.hashes.takeIf { it.isNotEmpty() })
        set(SILENCE_PREV, s.silence.previousFilter)
    }

    private companion object {
        val THEME = stringPreferencesKey("theme")
        val LANGUAGE = stringPreferencesKey("language")
        val THRESHOLD = floatPreferencesKey("threshold")
        val HOLD = intPreferencesKey("hold_seconds")
        val WINDOW = intPreferencesKey("window_seconds")
        val AUDIO_TAIL = intPreferencesKey("audio_tail_seconds")
        val OUTPUT = stringPreferencesKey("alert_output")
        val ALERT_SETTING = stringPreferencesKey("default_alert_setting")
        val ACKNOWLEDGED_WARNINGS = stringSetPreferencesKey("acknowledged_risky_warnings")
        val GAIN = intPreferencesKey("alert_gain_pct")
        val SOFT_ENABLED = booleanPreferencesKey("soft_alert_enabled")
        val ALERT_WEARABLES = booleanPreferencesKey("alert_wearables")
        val SOFT_WINDOW_MIN = intPreferencesKey("soft_alert_window_min")
        // On this device only: never in the pairing material or any sealed entry.
        val ADAPT_VOLUME = booleanPreferencesKey("adapt_start_volume")
        val ADAPT_OFFER_DISMISSED = booleanPreferencesKey("adapt_offer_dismissed")
        val SILENCE = booleanPreferencesKey("silence_while_monitoring")
        val ADVANCED = booleanPreferencesKey("advanced")
        val URLS = stringPreferencesKey("signaling_urls")
        val ONLY_LOCAL = booleanPreferencesKey("only_local")
        val TURN = stringPreferencesKey("turn_url")
        val HEARTBEAT = intPreferencesKey("heartbeat_seconds")
        val TALK_ENABLED = booleanPreferencesKey("talk_back_enabled")
        // The old low/medium/high name key is dropped: the app was never released (design §4).
        val TALK_VOLUME_PCT = intPreferencesKey("talk_volume_pct")
        val TALK_CHIME = booleanPreferencesKey("talk_chime")
        val FLASH = booleanPreferencesKey("flash_enabled")
        val DEVICE_NAME = stringPreferencesKey("device_name")
        val TALK_COACH = booleanPreferencesKey("talk_coach_seen")
        val ALARM_TONE = stringPreferencesKey("connection_alarm_tone")
        // Night mode is a presentation preference, not secret (`ui-appearance`).
        val NIGHT_MODE = stringPreferencesKey("night_mode")
        val NIGHT_FROM = intPreferencesKey("night_from_minute")
        val NIGHT_TO = intPreferencesKey("night_to_minute")
        val NIGHT_OVERRIDE_ON = booleanPreferencesKey("night_override_on")
        val NIGHT_OVERRIDE_UNTIL = longPreferencesKey("night_override_until_wall")
        val ROLE = stringPreferencesKey("role")
        val LAST_ROLE = stringPreferencesKey("last_role")
        val DEFAULT_ROLE = stringPreferencesKey("default_role")
        // Stored for "Ask every time", so an absent key still means "update from a single role".
        /** Stored for "no default role"; an older "Ask every time" wrote the same value. */
        const val ASK = "ask"
        private const val DISCREET_STYLE = "DISCREET"
        // Stored names of the old escalation delays that led to a later sound ("OFF" did not).
        private val DELAYED_ESCALATIONS = setOf("ONE_MINUTE", "TWO_MINUTES", "FIVE_MINUTES")
        val ONBOARDING = booleanPreferencesKey("onboarding_done")
        val PERMISSIONS_INTRO = booleanPreferencesKey("permissions_intro_done")
        val MONITORING = booleanPreferencesKey("monitoring_active")
        val PEER_NAME = stringPreferencesKey("peer_name")
        // Stored key strings keep the old "snooze" names so an upgrade finds a saved pause.
        val LEGACY_PAUSE = longPreferencesKey("snooze_until_wall")
        val LAST_TEST = longPreferencesKey("last_test_wall")
        // The alert style and its escalation delay of the model before `rework-noise-alerting`:
        // read once by the migration, then removed.
        val ALERT_STYLE = stringPreferencesKey("alert_style")
        val DISCREET_ESCALATION = stringPreferencesKey("discreet_escalation")

        fun peerKey(r: Role) = stringPreferencesKey("peer_name_${r.name.lowercase()}")

        fun pauseKey(r: Role) = longPreferencesKey("snooze_until_wall_${r.name.lowercase()}")

        fun pauseNoiseSeenKey(r: Role) =
            booleanPreferencesKey("snooze_noise_seen_${r.name.lowercase()}")

        fun softWindowKey(r: Role) =
            longPreferencesKey("soft_window_until_wall_${r.name.lowercase()}")

        fun lastTestKey(r: Role) = longPreferencesKey("last_test_wall_${r.name.lowercase()}")

        fun pairingKey(r: Role) = stringPreferencesKey("pairing_id_${r.name.lowercase()}")

        val SILENCE_ACTIVE = booleanPreferencesKey("silence_active")
        val SILENCE_RULE = stringPreferencesKey("silence_rule_id")
        val BT_SALT = stringPreferencesKey("bluetooth_kept_salt")
        val BT_KEPT = stringSetPreferencesKey("bluetooth_kept")
        val SILENCE_PREV = intPreferencesKey("silence_prev_filter")
    }
}
