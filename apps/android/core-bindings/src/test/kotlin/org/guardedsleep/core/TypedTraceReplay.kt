package org.guardedsleep.core

import org.json.JSONObject
import uniffi.guardedsleep_core.ChannelPlan
import uniffi.guardedsleep_core.InviteMailbox
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.MailboxKind
import uniffi.guardedsleep_core.ParentSecret
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.TalkLevel

/**
 * The typed trace replay of [ConformanceTest]: lowers a committed trace into generated UniFFI types
 * and summarises the lifted actions the way the committed expectation does.
 */
internal fun hexBytes(text: String) = text.chunked(2).map { it.toInt(16).toByte() }.toByteArray()

private fun parentSecretOf(c: JSONObject) =
    if (c.isNull("pinned_parent")) null else ParentSecret(hexBytes(c.getString("pinned_parent")))

private fun mailboxesOf(c: JSONObject): List<InviteMailbox> =
    c.optJSONArray("mailboxes")?.let { a ->
        (0 until a.length()).map {
            val m = a.getJSONObject(it)
            InviteMailbox(
                MailboxKind.valueOf(m.getString("kind").uppercase()),
                m.getString("url"),
            )
        }
    } ?: emptyList()

internal fun linkConfig(c: JSONObject) =
    LinkConfig(
        role = if (c.getString("role") == "baby") Role.BABY else Role.PARENT,
        pskB64url = c.getString("psk_b64url"),
        seed = hexBytes(c.getString("seed")),
        pairedBefore = c.getBoolean("paired_before"),
        heartbeatIntervalMs = c.getLong("heartbeat_interval_ms").toULong(),
        alarmAfterMs = c.getLong("alarm_after_ms").toULong(),
        noiseThreshold = c.getDouble("noise_threshold"),
        noiseHoldMs = c.getLong("noise_hold_ms").toULong(),
        windowMs = c.optLong("window_ms", 20_000L).toULong(),
        audioTailMs = c.optLong("audio_tail_ms", 15_000L).toULong(),
        requireDtlsFingerprint = c.getBoolean("require_dtls_fingerprint"),
        pinnedParent = parentSecretOf(c),
        pinWindowUntilS =
            if (c.isNull("pin_window_until_s")) null else c.getLong("pin_window_until_s").toULong(),
        deviceName = c.optString("device_name", ""),
        mailboxes = mailboxesOf(c),
        allowDevLoopback = c.optBoolean("allow_dev_loopback", false),
        onlyLocal = c.optBoolean("only_local", false),
        projectHost = c.optString("project_host", "").ifEmpty { null },
        connectedSinceStart = c.optBoolean("connected_since_start", false),
        manager = c.optBoolean("manager", false),
        parentName = c.optString("parent_name", ""),
        removedAtS = if (c.isNull("removed_at_s")) null else c.getLong("removed_at_s").toULong(),
    )

private fun plan(p: JSONObject) = ChannelPlan(p.getBoolean("on"), p.getLong("delay_ms").toULong())

private fun attempt(i: JSONObject) = i.optLong("attempt").toUInt()

private val inputs: Map<String, (JSONObject) -> LinkInput> =
    mapOf(
        "start" to { i -> LinkInput.Start(i.getLong("entropy").toULong()) },
        "tick" to { _ -> LinkInput.Tick },
        "wall_clock" to { i -> LinkInput.WallClock(i.getLong("unix_s").toULong()) },
        "network_available" to { _ -> LinkInput.NetworkAvailable },
        "mailbox_opened" to { i -> LinkInput.MailboxOpened(i.getLong("id").toUInt()) },
        "mailbox_closed" to
            { i ->
                LinkInput.MailboxClosed(i.getLong("id").toUInt(), i.getString("reason"))
            },
        "mailbox_frame" to
            { i ->
                LinkInput.MailboxFrame(i.getLong("id").toUInt(), i.getString("bytes"))
            },
        "attempt_local_description" to
            { i ->
                LinkInput.AttemptLocalDescription(
                    attempt(i),
                    i.getString("sdp_type"),
                    i.getString("sdp"),
                )
            },
        "attempt_data_open" to { i -> LinkInput.AttemptDataOpen(attempt(i)) },
        "attempt_data_message" to
            { i ->
                LinkInput.AttemptDataMessage(attempt(i), i.getString("text"))
            },
        "attempt_dtls_fingerprint" to
            { i ->
                LinkInput.AttemptDtlsFingerprint(attempt(i), i.getString("fingerprint"))
            },
        "attempt_pc_state" to
            { i ->
                LinkInput.AttemptPcState(attempt(i), i.getString("state"))
            },
        "audio_level" to { i -> LinkInput.AudioLevel(i.getDouble("rms")) },
        "set_talk" to { i -> LinkInput.SetTalk(i.getBoolean("pressed")) },
        "talk_mic_attached" to { _ -> LinkInput.TalkMicAttached },
        "talk_mic_failed" to { _ -> LinkInput.TalkMicFailed },
        "alert_preempts_talk" to { _ -> LinkInput.AlertPreemptsTalk },
        "talk_chime_done" to { i -> LinkInput.TalkChimeDone(attempt(i)) },
        "talk_level" to { i -> LinkInput.TalkLevel(i.getDouble("rms")) },
        "talk_settings_opened" to { _ -> LinkInput.TalkSettingsOpened },
        "talk_rtp_outside_grant" to { i -> LinkInput.TalkRtpOutsideGrant(attempt(i)) },
        "set_raw_capture" to { i -> LinkInput.SetRawCapture(i.getBoolean("raw")) },
        "set_talk_muted" to { i -> LinkInput.SetTalkMuted(i.getBoolean("muted")) },
        "set_alert_setting" to
            { i ->
                LinkInput.SetAlertSetting(
                    plan(i.getJSONObject("vibration")),
                    plan(i.getJSONObject("sound")),
                )
            },
        "start_pause" to
            { i ->
                LinkInput.StartPause(
                    i.getLong("duration_ms").toULong(),
                    i.getBoolean("undo_extended"),
                )
            },
        "change_pause" to { i -> LinkInput.ChangePause(i.getLong("duration_ms").toULong()) },
        "end_pause" to { _ -> LinkInput.EndPause },
        "undo_pause" to { _ -> LinkInput.UndoPause },
        "restore_pause" to
            { i ->
                LinkInput.RestorePause(i.getLong("until_ms").toULong(), i.getBoolean("noise_seen"))
            },
        "set_soft_alert" to
            { i ->
                LinkInput.SetSoftAlert(i.getBoolean("enabled"), i.getLong("window_ms").toULong())
            },
        "restore_soft_window" to
            { i ->
                LinkInput.RestoreSoftWindow(i.getLong("until_ms").toULong())
            },
        "set_talk_back" to
            { i ->
                LinkInput.SetTalkBack(
                    i.getBoolean("enabled"),
                    TalkLevel(i.getInt("level").toUByte()),
                    i.getBoolean("chime"),
                )
            },
    )

internal fun linkInput(i: JSONObject): LinkInput {
    val type = i.getString("type")
    val build = inputs[type] ?: error("trace input $type has no typed mapping")
    return build(i)
}

private fun snake(name: String) = name.replace(Regex("([a-z])([A-Z])"), "$1_$2").lowercase()

private fun detail(a: JSONObject) =
    listOf("attempt", "frame", "text", "sdp")
        .mapNotNull { k -> a.opt(k)?.let { "$k=$it" } }
        .joinToString(",")

// The fields of the pause and soft alert events that the replay compares besides the kind.
private val eventFields =
    mapOf(
        "pause_started" to listOf("until_ms"),
        "pause_ended" to listOf("reason"),
        "noise_alert_started" to listOf("soft", "test"),
        "soft_window_opened" to listOf("until_ms"),
        "alert_channel_due" to listOf("channel"),
        "alert_tone_due" to listOf("index"),
        "alert_volume_step" to listOf("index"),
    )

private fun eventDetail(e: JSONObject) =
    eventFields[e.getString("type")].orEmpty().map { k -> "$k=${e.get(k)}" }.joinToString(",")

private fun lifted(e: LinkEvent): String =
    when (e) {
        is LinkEvent.PauseStarted -> "until_ms=${e.untilMs}"
        is LinkEvent.PauseEnded -> "reason=${snake(e.reason.name)}"
        is LinkEvent.NoiseAlertStarted -> "soft=${e.soft},test=${e.test}"
        is LinkEvent.SoftWindowOpened -> "until_ms=${e.untilMs}"
        is LinkEvent.AlertChannelDue -> "channel=${snake(e.channel.name)}"
        is LinkEvent.AlertToneDue -> "index=${e.index}"
        is LinkEvent.AlertVolumeStep -> "index=${e.index}"
        else -> ""
    }

private fun emitSummary(kind: String, detail: String) =
    if (detail.isEmpty()) "emit:$kind" else "emit:$kind:$detail"

internal fun expectedSummary(a: JSONObject): String =
    if (a.getString("type") == "emit") {
        val e = a.getJSONObject("event")
        emitSummary(e.getString("type"), eventDetail(e))
    } else "${a.getString("type")}:${detail(a)}"

internal fun actionSummary(a: LinkAction): String {
    val kind = snake(a::class.simpleName!!)
    return when (a) {
        is LinkAction.Emit -> emitSummary(snake(a.event::class.simpleName!!), lifted(a.event))
        is LinkAction.MailboxSend -> "$kind:frame=${a.frame}"
        is LinkAction.SetRemoteDescription -> "$kind:attempt=${a.attempt},sdp=${a.sdp}"
        is LinkAction.SendData -> "$kind:attempt=${a.attempt},text=${a.text}"
        else -> attemptSummary(kind, a)
    }
}

private fun attemptSummary(kind: String, a: LinkAction): String =
    when (a) {
        is LinkAction.CreateAttempt -> "$kind:attempt=${a.attempt}"
        is LinkAction.CloseAttempt -> "$kind:attempt=${a.attempt}"
        is LinkAction.CreateOffer -> "$kind:attempt=${a.attempt}"
        is LinkAction.CreateAnswer -> "$kind:attempt=${a.attempt}"
        is LinkAction.SetTalkMic -> "$kind:attempt=${a.attempt}"
        is LinkAction.SetPlaybackDucked -> "$kind:attempt=${a.attempt}"
        is LinkAction.PlayTalkChime -> "$kind:attempt=${a.attempt}"
        is LinkAction.SetTalkPlayback -> "$kind:attempt=${a.attempt}"
        else -> "$kind:"
    }
