# Logic review: Android platform and UI-state layer, plus web parity

Scope: read-only code reading. No builds or tests run. Base path P = apps/android/platform/src/main/kotlin/org/guardedsleep/app/.
Confidence: V = verified in code end to end, P = plausible, not fully traced.

## Summary

The platform layer follows the "core decides" rule well. Most findings are not wrong decisions
but missing guardrails: conditions that silently defeat the alarm (volume, DND, channel
downgrade) are shown only as a banner, and one UI mute state can diverge from the audio engine.

## Findings

### L-01 IMPORTANT (V): 60-minute Listen limit leaves audio playing while the UI says "muted"

- Scenario: parent taps Listen, leaves the phone for 60 min. `ParentModel.onTick` calls
  `listen.endAtLimit(now)` (P link/ParentModel.kt:446) -> `ListenState.stop()` (link/ListenState.kt:30-41):
  mode OFF and `effects.listenStopped()` (sends `SetListen(false)`). `events.applyMute()`
  (link/NoiseEventTracker.kt:100) is not called. The core echoes `ListenChanged` only on the baby
  side, so the parent never gets a callback that re-applies the mute.
- Actual: `publish()` computes `audioMuted = !events.audible()`, which turns true, so the UI shows
  "muted"; the engine keeps `appliedMuted=false`, so the baby's audio keeps playing. UI and device disagree.
  The test (platform/src/test/.../ParentModelTest.kt:540-548) asserts mode OFF and `listenStopped==1`, not the mute.
- Also: the limit is a platform timer. Safety/policy logic is meant to live in the core (AGENTS 5.1).
  The same constant exists in web (apps/web/src/lib/platform/listen-state.ts, policy.ts:37), so
  both platforms copy it.
- Fix: call `events.applyMute()` right after the limit stop (one line plus a test on the engine mute), or move the limit into the core.

### L-02 IMPORTANT (P, safety-relevant): conditions that defeat the alarm are banner-only and polled every 5 min

- Readiness (P readiness/ReadinessChecker.kt, ControllerRunHost.recheckReadinessIfDue) is rechecked
  every 5 min and on foreground; the result is shown only as a banner (`ParentMonitorBanners`
  shows `readiness.first()`) or in a sheet. No notification, tone or haptic when a condition
  appears during the night: alarm volume turned to 0, a Bedtime/DND schedule turning on, the alarm
  channel muted, battery optimisation switched on by the OS.
- Scenario: parent starts monitoring at 21:00 with volume fine; at 22:00 a Bedtime schedule turns on
  Total Silence. The channel `bypassDnd` does not beat total silence, and USAGE_ALARM tones are
  also blocked. A noise alert then makes no sound; the screen is dark, so nobody sees the banner.
- Fix direction: when a blocking check flips to bad while monitoring is active, post one high-importance
  "Alerts may not be heard: <reason>" notice (and optionally haptic). Keep the banner as the persistent view.
  A parent lying in bed with a dark screen is the only reader, so a banner is the wrong channel.

### L-03 IMPORTANT (V): readiness does not detect a downgraded alarm channel

- `notificationsEnabled` (P readiness/AndroidReadinessEnv.kt:26) only compares to IMPORTANCE_NONE.
  A user (or OEM) setting the alarm channel to LOW/MIN, or removing sound/heads-up, still passes.
  Channels are created once and `ensure` does not repair them. Result: no heads-up and no
  full-screen intent for a noise alert, with a green readiness state.
- Fix: treat importance < HIGH as "notifications blocked" for ALARM_NOISE and ALARM_LINK.

### L-04 IMPORTANT (P): no audio focus handling anywhere

- rg for requestAudioFocus, AUDIOFOCUS, setMode finds nothing (only MODE_IN_COMMUNICATION in the
  ambient capture). Live baby audio (WebRTC ADM, USAGE_ALARM) and the tones neither request focus
  nor react to losing it. Effects: an incoming call or a music/podcast app can pause or compete
  with the baby audio; the app does not know. When the call ends nothing is re-asserted. Bluetooth/SCO route
  behaviour was not verified.
- Fix direction: request transient-may-duck/alarm focus for the alert and listen sessions; on loss
  surface "baby audio interrupted" in state and re-unmute on gain. Verify on device (call during listen).

### L-05 IMPORTANT (P): baby DND rule can stay on when access was revoked

- `SilenceController.deactivate()` (P silence/SilenceController.kt:83) clears the stored marker even when
  `hasAccess()` is false, so the AutomaticZenRule/interruption filter is not removed and the marker that
  would allow a later cleanup is gone. `restoreLeftover` orphan cleanup needs access too.
- Scenario: baby phone, user revokes notification-policy access during the night, then stops. DND
  stays on after the app is closed; the phone is silent in the morning and the app has no record.
- Fix: keep the marker until the removal succeeded; show the "silence left on" notice with a settings shortcut.

### L-06 MINOR (P): pause start does not reset the tracker's `active`

- `NoiseEventTracker.onPauseStarted` (link/NoiseEventTracker.kt:126) does not clear `active` or
  `raisedEventId`; `noiseAlertActive` can stay true during a pause until the core's NoiseEnded.
  Not checked in the core whether NoiseEnded always follows. If not, the UI could show "alert running" during a pause.

### L-07 MINOR (V): cleanup gaps in AlertController

- `noiseEnded()` (alerts/AlertController.kt:346) stops haptics, flash, wake lock and notification but not `tones.stop()`;
  stopping the tone depends on other paths (pause, ack, claim). Needs a check that every end path stops the loop.
- `clear()` (:509) does not cancel PLACES_FULL, REMOVED or REMOVAL_NOTICE notifications; the peer-stopped
  notice (ALARM_LINK, high) is not ongoing, has no ack action and is cancelled only in `clear()`.
  After a process restart a stale "baby stopped" notice can stay in the shade.

### L-08 MINOR / design (V): platform repeat loops for link outage feedback

- Link haptics and tones repeat on a platform Handler (`repeat()`) following `FeedbackPlans.forLink`
  (alerts/FeedbackPlan.kt). The plan comes from the core level, so the decision is the core's, but the
  repetition clock is the platform's. AGENTS 5.1 calls platform timer alarms bugs. If the Handler is
  starved (Doze, wake lock released) the repetition stops while the level stays high. Acceptable only
  if the core re-emits per interval (`AlertToneDue` exists for noise, not obviously for link). Worth aligning.
- `FeedbackPlans.forLink` also overrides the core: FAILED_NEEDS_USER with `wasConnected` is mapped
  to level 2 "whatever the core says". A second decision point in the platform.

### L-09 MINOR (V): missed-alert notice is silent

- A "you missed an alert" notice goes on INFO (IMPORTANCE_LOW). A parent who slept through the alert
  and wakes later sees a silent entry among other low notices. By design, but it is the one message
  that matters most after a miss. Consider the NOTICE channel (default) for it.

### L-10 IMPORTANT (V): pause restore after stop/forget semantics are per role, not visible

- `restorePause` (link/ParentIntents.kt:135) restores a stored wall-clock pause in every new parent
  run; `enterRole` clears the in-memory pause on a role change and `withoutPairingState(clearPause=roleEmpty)`
  keeps it when another pairing exists. A pause started with baby A therefore continues when the parent
  starts monitoring baby B, and "Stop" does not end it. Pause is per device in storage, but the user
  sees it as a property of a baby. Spec says only "survives reconnects and app restarts" (parent-alerts:272).
- Scenario: parent pauses 30 min for baby A, stops, starts baby B in 10 min: B is paused with ~20 min left,
  with no hint why. Not verified whether the UI makes the pause visible on B's monitor first. Direction: make Stop clear a pause, or key it to the pairing id, and say so.

### L-11 MINOR (P): `restorePause` uses wall clock

- Wall time conversion: a clock change (NTP step, timezone is fine, manual) moves the restored end.
  Core caps at 30 min (PAUSE_MAX_MS, constants.rs:156), so the harm is bounded to 30 min.

### L-12 MINOR (P): foreground service wake lock without timeout

- MonitorService holds a partial wake lock with no timeout and START_STICKY for the parent. Intended for
  a night run; but a stuck run after an unhandled outcome (UNREADABLE retried once) keeps the CPU awake.
  Battery risk only; the baby side posts a "tap to resume" prompt when the background start is refused (correct).

## Spec and UX consistency notes (logic, not style)

- Mute semantics are split over four mechanisms: engine mute (default muted), alert sound step, listen,
  after-talk listen, plus the `audioMuted` UI flag derived from one tracker. Any path that changes one
  without calling `applyMute()` produces L-01-type divergences. Suggest one function owning "desired mute"
  and a test asserting engine mute == !audible for every event.
- Live audio plays on the alarm stream (volume = alarm volume). The parent cannot tell which volume
  controls the baby's voice and which the alert; the readiness check "alarm volume low/zero" is the only hint.
- `SpeakerRoute` affects only the app's tones; live audio follows system routing (setSpeakerOnly is empty by
  design). With headphones or Bluetooth connected, tone and baby audio may come out of different devices.
  Readiness lists headphones/Bluetooth as warnings, so this is known but invisible during the alert.

## Not verified

- BabyModel, BabyHubHost, LinkRunner(s), SettingsRepository internals; per-device vs per-pairing split of
  every setting (only the pause/soft-window fields were checked).
- The UI screens in apps/android/app/.../ui/screens and how sheets react to state changes.
- openspec/changes/monitor-over-lock-screen and the specs audio-monitoring, connection-status,
  link-supervision, ui-appearance, talk-back (only parent-alerts pause lines were checked).
- Web platform and screens parity beyond the listen limit duplication (L-01); no other Android/web difference was checked.
- Behaviour on a real device (Doze, call, Bluetooth, DND schedule): all device claims are from code only.
- Whether the core emits NoiseEnded after a pause start (L-06).

## Second pass

Line numbers were taken during reading; re-check with `rg -n` before citing. Read-only, nothing built or run.

### L-13 IMPORTANT (plausible): a core exception is swallowed, so nothing alarms and the UI still says "monitoring"

- Evidence: platform LinkRunner.kt `dispatch()` (~:431-445) catches core exceptions, logs `core_...` and returns; `post()` (~:732) catches Exception and only logs. An exception inside `execute` drops the rest of that action batch.
- Scenario: the core throws on one input (bad state, binding error). Ticks continue or stop silently, no supervision runs, no link alarm is raised, the foreground notification still reads as monitoring. Expected: a fatal run failure becomes the "monitoring stopped" alarm and a run restart.
- Fix direction: treat any core exception as fatal for the run: raise the STOPPED link alarm, tear down and resume from storage once.

### L-14 IMPORTANT (verified): "Speaker only" (alertOutput) does nothing for live baby audio

- Evidence: RunSettingsSync pushes `setSpeakerOnly` to the engine; LibWebRtcMediaEngine.kt:289-293 is deliberately empty. Only the app's own tones follow SpeakerRoute. The probe sheet (ParentMonitorSheets ProbeIntro) prints the output choice as if it covered the test.
- Scenario: parent with headphones or a watch sets Speaker only, starts Listen: baby audio still goes to the default route. Expected: either routed or the setting says "alert tones only".
- Fix direction: relabel to alert tones only (KISS) or implement routing.

### L-15 IMPORTANT (plausible): toggling "only local" mid-session restarts the link

- Evidence: LinkController.updateSettings -> `restartForOnlyLocal` -> `resumeRun` from the stored pairing.
- Scenario: the parent flips the switch at night: the link drops and reconnects; in-memory Listen, a running noise alert and the claim are lost (pause and soft window are restored from storage). Expected: a confirm or "applies at next start", or a restart that keeps state.
- Fix direction: apply on next start, or show "reconnecting" feedback explicitly.

### L-16 IMPORTANT (verified): a test alert while not connected ends in a different path than when connected

- Evidence: ParentIntents.kt:106-115 `requestTestAlert`: connected -> core `requestLocalTest` (full chain, `lastTestWallMs` set by the core path); not connected -> `alerts.noiseAlert(probe=true)` directly, bypassing the core's pause/step logic and writing `lastTestWallMs` itself.
- Scenario: during a pause, or while the link is down, the probe still rings at full strength; and the "tested" timestamp is set although the baby path was never tested. The sheet only warns with `probe_local_only` text.
- Fix direction: one path via the core; offline test labelled "this phone only" and not counted as a readiness proof.

### L-17 IMPORTANT (plausible): process death or service restart loses Listen, a running alert and the claim

- Evidence: Run per-run state (`autoListenDone`, `ackStopPending`, `verified`) in memory only (LinkRun.kt); restore covers only pause (`restorePause`) and soft window; `shouldResumeHost` resumes the host from `monitoringActive`.
- Scenario: OS kills the parent process during a noise alert: after resume the core starts fresh, the parent may get a new alert from step 0 or none; Listen is off silently. Expected: at least a visible "restarted" note so the parent knows state was reset.
- Fix direction: a restart notice (once) and tests for what is promised to survive; document the list.

### L-18 MINOR (plausible): one AlertActivity `kind` for noise and link alerts

- Evidence: AlertActivity.kt:33,47,102 (`kind` from intent extra and `onNewIntent`), manifest `singleInstance`, FSI target per kind (AlertNotifications.kt:280-281).
- Scenario: noise alert active, then link alarm arrives: unlocked phone gets a heads-up only; locked phone flips `kind` and the noise screen is replaced while its sound and haptics continue. The reverse also holds. Expected: one screen with both states (noise on top, connection strip) or a defined priority.
- Fix direction: derive the screen from state (highest priority of noise vs link), not from the last intent.

### L-19 MINOR (verified): baby side attribution with two connected parents

- Evidence: BabyModel.kt single `parentName` set on every `ParentConnected`; `lastTalk` on TalkActive(false) uses it; kiosk shows it only while CONNECTED (BabyKioskScreen.kt:422).
- Scenario: two parents connected, parent A talks, parent B connected last: "last talk" is attributed to B. Kiosk name shows the last connected parent only.
- Fix direction: carry the parent/link id in the talk event; show "2 parents" when more than one is connected.

### L-20 MINOR (verified): platform timer duplicates a core rule

- Evidence: BabyModel.kt `MIC_SILENT_MS = 30_000` ("same window as the core's mic_silent"), decided in `onMicLevel`. AGENTS.md 5.1: safety logic lives once in the core.
- Scenario: core and platform constants diverge, the baby screen and the core's mic warning disagree.
- Fix direction: show only the core's mic_silent state.

### L-21 MINOR (plausible): `seenThroughHub` hides a failing run

- Evidence: BabyModel.kt forces CONNECTED/level 0 when any seat is trusted.
- Scenario: seat 1 healthy, seat 2's run is in trouble: the baby kiosk and chip show all fine. By design for the kiosk but the baby never learns that one parent has lost the link.
- Fix direction: show a count (the "N of 2 connected" exists only when total >= 2 and is the only hint); make it visible when connected < total for longer than a minute.

### L-22 MINOR (verified): over-keyguard unlock gate differs by action type

- Evidence: KeyguardUnlockGate.request runs the action after a successful unlock (design D3); KeyguardManageGate and KeyguardInviteGate run nothing afterwards (user must tap again, KeyguardUnlockGate.kt:60-76).
- Scenario: after the system unlock "Manage places" and "Invite parent" do nothing visible; ordinary actions continue. Inconsistent, reads as a dead tap.
- Fix direction: continue the action after unlock, or show a short "unlocked, tap again" hint.

### L-23 MINOR (plausible): sheets are local UI state and are not closed by state changes

- Evidence: ParentMonitorScreen `MonitorUi.sheet` is cleared only on user action or `OnOverKeyguard`; ProbeSheet has a local 5 s stage timer; SilenceSheet stays open while a request is pending/failed.
- Scenario: a probe or a pause sheet is open when a real noise alert or a link alarm starts: the sheet stays over the monitor, the alert is only the notification or AlertActivity. When the user returns, the stale sheet (e.g. probe "running") can still be shown.
- Fix direction: close sheets that are not alert-related on alert start, or make the sheet state a function of the contract state.

### monitor-over-lock-screen vs code

- The change is mostly built: `LocalOverKeyguard`, `OverKeyguardRefresh`, names hidden (ConnectionWidgets.kt:28, BabyKioskScreen.kt:152,422), `KeyguardUnlockGate`. tasks.md shows 21 done, 1 open (not checked which). I did not find an implementation gap in the read parts; the unlock-follow-up inconsistency is L-22. Not verified: Talk over keyguard (`talkAllowed`), sheet-close edge on all screens, the lock-time AlertActivity names.

### Web parity (read page-watch.ts, alert-sink.ts, audio.ts only)

- W-1 IMPORTANT (plausible): a web tab cannot guarantee background operation. It warns (`page_hidden`, `wake_lock_off`, `resumed_from_sleep` in page-watch.ts `unitWarnings`) but only as unit warnings; screen lock stops timers and audio, so a locked or hidden parent tab can miss alerts while Android keeps a foreground service. User-visible difference: the web client is a "keep the screen on and the tab in front" product; the copy must say so before start.
- W-2 MINOR (plausible): web vibration (`navigator.vibrate`) is absent on iOS Safari and desktop; the vibration alert channel is silently missing there.
- W-3 MINOR: the 60-min Listen limit is a platform timer on web too (policy.ts:37, listen-state.ts), same L-01 pattern.
- Web has no over-lock-screen monitor (out of scope in the proposal) and no system-level alert screen; alerts rely on audio via AudioContext, which needs a user gesture to resume (audio.ts:116).

### Not verified in the second pass

- ConnectionAlert.kt, ParentMonitorBanners.kt, BabyMonitorScreen.kt internals; overlays (Overlays) and what shows when a noise alert and a connection alert are active at the same time in the monitor screen (only the AlertActivity side, L-18).
- BabyHub join/rejoin window UI, places full and manager removal on the kiosk.
- Web screens (apps/web/src/screens), web-controller restart behaviour, web connection alarm.
- Whether core time-jump handling covers Doze tick stalls (LinkRunner uses scheduleWithFixedDelay).
