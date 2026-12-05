package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SilenceRequest
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.model.SoundEventUi
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.junit.Test

class ParentMonitorShots : ShotBase() {
    private val quietSince = WALL - 14 * 60_000L
    private val base =
        ParentMonitorState(
            link = Connected,
            peer = PeerStatusUi(batteryPct = 82, charging = true, silence = SilenceStatus.SILENT),
            level = 0.04f,
            quietSinceWallMs = quietSince,
        )

    private fun shoot(
        name: String,
        state: ParentMonitorState,
        look: ShotLook = ShotLook(),
        sheet: ParentSheet? = null,
        app: AppState? = null,
        settings: SettingsState = SettingsState(),
    ) {
        val c =
            FakeAppController(
                app =
                    app
                        ?: AppState(
                            role = Role.PARENT,
                            onboardingDone = true,
                            paired = true,
                            monitoring = true,
                            peerName = null,
                        ),
                parent = state,
                settings = settings,
            )
        shot("parent_monitor/$name", look) {
            ParentMonitorScreen(c, onSettings = {}, initialSheet = sheet)
        }
    }

    @Test fun connectedQuiet() = shoot("connected_quiet", base)

    @Test
    fun chooseAnotherConnection() {
        val auto =
            AppState(
                role = Role.PARENT,
                onboardingDone = true,
                paired = true,
                monitoring = true,
                autoStarted = true,
            )
        shoot(
            "auto_started_connecting",
            ParentMonitorState(link = link(LinkPhase.CONNECTING)),
            app = auto,
        )
        shoot("sheet_more_auto_started", base, sheet = ParentSheet.MORE, app = auto)
    }

    @Test
    fun talkStates() {
        val s = SettingsState(talkCoachSeen = true)
        shoot("talk_requesting", base.copy(talk = TalkUi.Requesting), settings = s)
        shoot(
            "talk_speaking",
            base.copy(talk = TalkUi.Talking(ELAPSED + 20_000), noisePause = NoisePause.YOU),
            settings = s,
        )
        shoot(
            "talk_last_seconds",
            base.copy(talk = TalkUi.Talking(ELAPSED + 3_000), noisePause = NoisePause.YOU),
            settings = s,
        )
        shoot(
            "talk_unavailable_off",
            base.copy(talk = TalkUi.Unavailable(TalkUnavailable.OFF)),
            settings = s,
        )
        shoot(
            "talk_ended_unconfirmed",
            base.copy(talkEnd = TalkEnd.NO_ANSWER, talkUnconfirmed = true),
            settings = s,
        )
        shoot("talk_coach", base)
        shoot(
            "talk_permission_sheet",
            base.copy(talkPermission = TalkPermission.NEEDED),
            settings = s,
        )
        shoot(
            "talk_de",
            base.copy(talk = TalkUi.Requesting),
            settings = s,
            look = ShotLook(locale = "de"),
        )
    }

    @Test
    fun calmMonitorStates() {
        val s = SettingsState(talkCoachSeen = true, lastTestWallMs = WALL - 4 * 3_600_000L)
        val since = ELAPSED - 87 * 60_000L
        shoot("calm_monitor", base.copy(monitoringSinceElapsedMs = since), settings = s)
        shoot(
            "calm_monitor_2x",
            base.copy(monitoringSinceElapsedMs = since),
            settings = s,
            look = ShotLook(fontScale = 2f),
        )
        shoot(
            "calm_monitor_de",
            base.copy(monitoringSinceElapsedMs = since),
            settings = s,
            look = ShotLook(locale = "de"),
        )
        shoot(
            "mic_silent",
            base.copy(peer = base.peer.copy(micSilent = true), quietSinceWallMs = quietSince),
            settings = s,
        )
        shoot(
            "banners_four",
            base.copy(
                peer = base.peer.copy(micSilent = true, batteryPct = 14, charging = false),
                readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
            ),
            settings = s.copy(alertStyle = AlertStyle.DISCREET),
        )
    }

    @Test
    fun discreetIndicator() =
        shoot(
            "discreet_quiet",
            base,
            settings = SettingsState(alertStyle = AlertStyle.DISCREET),
        )

    @Test
    fun connectedNoise() =
        shoot(
            "connected_noise",
            base.copy(
                level = 0.7f,
                noiseAlertActive = true,
                noiseSinceWallMs = WALL - 20_000,
                quietSinceWallMs = null,
            ),
        )

    @Test
    fun afterNoise() =
        shoot(
            "after_noise",
            base.copy(
                level = 0.05f,
                quietSinceWallMs = null,
                lastSound = SoundEventUi(WALL - 90_000, 45_000),
            ),
        )

    @Test
    fun noiseSnoozed() =
        shoot(
            "noise_snoozed",
            base.copy(
                level = 0.6f,
                noiseAlertActive = true,
                noiseSinceWallMs = WALL - 20_000,
                quietSinceWallMs = null,
                pause = PauseUi(untilWallMs = WALL + 7 * 60_000L, noiseSeen = true),
            ),
        )

    @Test
    fun linkPhasesAndLevels() {
        shoot("link_connecting", ParentMonitorState(link = link(LinkPhase.CONNECTING)))
        for (lvl in 0..3) {
            val ago = longArrayOf(8_000, 35_000, 95_000, 200_000)[lvl]
            shoot(
                "link_reconnecting_l$lvl",
                ParentMonitorState(link = link(LinkPhase.RECONNECTING, lvl, ago), peer = base.peer),
            )
        }
        shoot(
            "link_peer_stopped",
            ParentMonitorState(link = link(LinkPhase.PEER_STOPPED, 0, 4_000), peer = base.peer),
        )
        shoot(
            "link_needs_pairing",
            ParentMonitorState(
                link =
                    link(LinkPhase.FAILED_NEEDS_USER, 0, 4_000, failureKey = "pairing_key_mismatch")
            ),
        )
        shoot(
            "link_update_required",
            ParentMonitorState(
                link = link(LinkPhase.FAILED_NEEDS_USER, 0, 4_000, failureKey = "update_required")
            ),
        )
        shoot("link_stopped", ParentMonitorState(link = link(LinkPhase.STOPPED)))
    }

    @Test
    fun noBackgroundService() {
        val off =
            AppState(
                role = Role.PARENT,
                onboardingDone = true,
                paired = true,
                monitoring = true,
                backgroundProtection = false,
            )
        shoot("no_background", base, app = off)
        shoot("no_background_de", base, app = off, look = ShotLook(locale = "de"))
    }

    @Test
    fun stalePairingHint() {
        val absent =
            ParentMonitorState(
                link =
                    link(
                            LinkPhase.RECONNECTING,
                            2,
                            700_000,
                            cause = org.guardedsleep.app.ui.model.CauseHint.PEER_ABSENT,
                        )
                        .copy(stalePairingHint = true)
            )
        shoot("stale_pairing_hint", absent)
        shoot("stale_pairing_hint_de", absent, look = ShotLook(locale = "de"))
    }

    @Test
    fun acknowledged() =
        shoot(
            "level2_acknowledged",
            ParentMonitorState(
                link = link(LinkPhase.RECONNECTING, 2, 95_000, ack = true),
                peer = base.peer,
            ),
        )

    @Test
    fun weakConnection() =
        shoot("weak_connection", base.copy(link = Connected.copy(quality = LinkQuality.POOR)))

    @Test fun restoredBanner() = shoot("restored", base.copy(restoredAfterMs = 83_000))

    @Test
    fun missedEvents() {
        shoot(
            "missed_some",
            base.copy(missed = MissedEventsUi(300_000, 3, true, endWallMs = WALL, loudest = 0.7f)),
        )
        shoot(
            "missed_one",
            base.copy(missed = MissedEventsUi(300_000, 1, true, endWallMs = WALL, loudest = 0.3f)),
        )
        shoot("missed_none", base.copy(missed = MissedEventsUi(300_000, 0, true, endWallMs = WALL)))
        shoot(
            "missed_unknown",
            base.copy(missed = MissedEventsUi(300_000, null, false, endWallMs = WALL)),
        )
    }

    @Test
    fun silenceChips() {
        for (s in SilenceStatus.values()) {
            shoot("silence_${s.name.lowercase()}", base.copy(peer = base.peer.copy(silence = s)))
        }
        shoot(
            "silence_web_baby",
            base.copy(peer = base.peer.copy(silence = SilenceStatus.UNKNOWN, isWebClient = true)),
        )
        shoot(
            "sheet_silence_web",
            base.copy(peer = base.peer.copy(silence = SilenceStatus.UNKNOWN, isWebClient = true)),
            sheet = ParentSheet.SILENCE,
        )
        shoot(
            "sheet_silence_may_ring",
            base.copy(peer = base.peer.copy(silence = SilenceStatus.MAY_RING)),
            sheet = ParentSheet.SILENCE,
        )
        shoot(
            "sheet_silence_failed",
            base.copy(
                peer = base.peer.copy(silence = SilenceStatus.MAY_RING),
                silenceRequest = SilenceRequest.FAILED,
            ),
            sheet = ParentSheet.SILENCE,
        )
        shoot(
            "sheet_silence_no_access",
            base.copy(peer = base.peer.copy(silence = SilenceStatus.NO_ACCESS)),
            sheet = ParentSheet.SILENCE,
        )
    }

    @Test
    fun readinessChips() {
        shoot("readiness_red", base.copy(readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO)))
        shoot("readiness_amber", base.copy(readiness = listOf(ReadinessIssue.DND_BYPASS_MISSING)))
        shoot(
            "readiness_headphones",
            base.copy(readiness = listOf(ReadinessIssue.HEADPHONES_CONNECTED)),
        )
        shoot("readiness_never_tested", base.copy(readiness = listOf(ReadinessIssue.NEVER_TESTED)))
        shoot(
            "readiness_many_chips",
            base.copy(
                readiness =
                    listOf(
                        ReadinessIssue.NOTIFICATIONS_BLOCKED,
                        ReadinessIssue.BATTERY_OPTIMIZED,
                        ReadinessIssue.NEVER_TESTED,
                    ),
                ownBatteryPct = 14,
                pause = PauseUi(untilWallMs = WALL + 600_000L),
            ),
        )
        shoot(
            "baby_battery_low",
            base.copy(peer = base.peer.copy(batteryPct = 12, charging = false)),
        )
        shoot(
            "sheet_readiness",
            base.copy(
                readiness =
                    listOf(
                        ReadinessIssue.ALARM_VOLUME_ZERO,
                        ReadinessIssue.FULL_SCREEN_BLOCKED,
                        ReadinessIssue.BATTERY_OPTIMIZED,
                    )
            ),
            sheet = ParentSheet.READINESS,
        )
    }

    @Test
    fun listenStates() {
        shoot("listen_on", base.copy(listen = ListenMode.ON))
    }

    @Test
    fun snoozeAndOthers() {
        shoot("paused", base.copy(pause = PauseUi(untilWallMs = WALL + 8 * 60_000L)))
        shoot(
            "paused_undo",
            base.copy(
                pause = PauseUi(untilWallMs = WALL + 10 * 60_000L, undoUntilWallMs = WALL + 8_000L)
            ),
        )
        shoot("sheet_probe", base, sheet = ParentSheet.PROBE)
        shoot(
            "sheet_probe_offline",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 1, 35_000)),
            sheet = ParentSheet.PROBE,
        )
        shoot(
            "sheet_help_reconnect",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 1, 35_000)),
            sheet = ParentSheet.HELP,
        )
        shoot("sheet_more", base, sheet = ParentSheet.MORE)
        shoot("dialog_stop", base, sheet = ParentSheet.STOP)
        shoot("security_warning", base.copy(securityWarning = true))
        shoot(
            "coach_first_run",
            base,
            app =
                AppState(
                    role = Role.PARENT,
                    onboardingDone = true,
                    paired = true,
                    monitoring = true,
                    coachPending = true,
                ),
        )
    }

    @Test
    fun unitWarningsAndNames() {
        val web =
            base.copy(
                peer =
                    base.peer.copy(
                        silence = SilenceStatus.UNKNOWN,
                        isWebClient = true,
                        charging = false,
                        unitWarnings =
                            listOf(
                                "page_hidden",
                                "not_charging",
                                "mic_permission_lost",
                                "wake_lock_off",
                                "resumed_from_sleep",
                            ),
                    )
            )
        shoot("unit_warnings", web)
        shoot("unit_warnings_de", web, look = ShotLook(locale = "de"))
        val named =
            AppState(
                role = Role.PARENT,
                onboardingDone = true,
                paired = true,
                monitoring = true,
                peerName = "Lena's tablet",
            )
        shoot("custom_name", base, app = named)
        shoot(
            "custom_name_l2",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 2, 95_000), peer = base.peer),
            app = named,
        )
        shoot(
            "stale_chips_l1",
            ParentMonitorState(
                link = link(LinkPhase.RECONNECTING, 1, 35_000),
                peer = base.peer.copy(unitWarnings = listOf("not_charging")),
            ),
        )
        shoot(
            "stale_chips_l1",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 1, 35_000), peer = base.peer),
            look = ShotLook(locale = "de"),
        )
        shoot("baby_threshold_line", base.copy(level = 0.3f, babyThreshold = 0.35f))
        shoot(
            "ack_note_de",
            ParentMonitorState(
                link = link(LinkPhase.RECONNECTING, 2, 95_000, ack = true),
                peer = base.peer,
            ),
            look = ShotLook(locale = "de"),
        )
        shoot("font200", base, look = ShotLook(locale = "de", fontScale = 2f))
        shoot(
            "font200_l2",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 2, 95_000), peer = base.peer),
            look = ShotLook(locale = "de", fontScale = 2f),
        )
    }

    @Test
    fun localesDe() {
        shoot("connected_quiet", base, look = ShotLook(locale = "de"))
        shoot(
            "reconnecting_l2",
            ParentMonitorState(link = link(LinkPhase.RECONNECTING, 2, 95_000), peer = base.peer),
            look = ShotLook(locale = "de"),
        )
        shoot(
            "connected_noise",
            base.copy(
                level = 0.7f,
                noiseAlertActive = true,
                noiseSinceWallMs = WALL - 20_000,
                quietSinceWallMs = null,
            ),
            look = ShotLook(locale = "de"),
        )
        shoot(
            "silence_screen_may_light",
            base.copy(
                peer = base.peer.copy(silence = SilenceStatus.SCREEN_MAY_LIGHT),
                readiness = listOf(ReadinessIssue.DND_BYPASS_MISSING),
            ),
            look = ShotLook(locale = "de"),
        )
        shoot(
            "missed_some",
            base.copy(missed = MissedEventsUi(300_000, 3, true, endWallMs = WALL, loudest = 0.7f)),
            look = ShotLook(locale = "de"),
        )
        shoot(
            "paused",
            base.copy(pause = PauseUi(untilWallMs = WALL + 8 * 60_000L)),
            look = ShotLook(locale = "de"),
        )
    }

    @Test
    fun localesFrEsPseudo() {
        for (l in listOf("fr", "es", "en-rXA")) {
            shoot(
                "connected_quiet",
                base.copy(readiness = listOf(ReadinessIssue.DND_BYPASS_MISSING)),
                ShotLook(locale = l),
            )
            shoot(
                "reconnecting_l1",
                ParentMonitorState(
                    link = link(LinkPhase.RECONNECTING, 1, 35_000),
                    peer = base.peer,
                ),
                ShotLook(locale = l),
            )
        }
    }
}
