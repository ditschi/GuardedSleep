<script lang="ts">
  import { alertStateLine } from "../lib/ui/alert-setting-view";
  import { pauseEndedNoteShows, statusLineOf } from "../lib/ui/status-line";
  import { onDestroy, untrack } from "svelte";
  import { useController, type ChildEndKind } from "../lib/contract";
  import type { MessageKey } from "../lib/i18n/keys";
  import { locale, t } from "../lib/i18n/store";
  import { useRouter } from "../lib/router-context";
  import {
    askForNotifications,
    browserNotifications,
    flashTitle,
    notifyAway,
  } from "../lib/ui/attention";
  import Button from "../lib/ui/Button.svelte";
  import BannerStack from "../lib/ui/BannerStack.svelte";
  import LinkLines from "../lib/ui/LinkLines.svelte";
  import Card from "../lib/ui/Card.svelte";
  import Dialog from "../lib/ui/Dialog.svelte";
  import { formatClock, formatDuration, formatDurationWords, levelWordKey } from "../lib/ui/format";
  import Glyph from "../lib/ui/Glyph.svelte";
  import LaptopParentGate from "../lib/ui/LaptopParentGate.svelte";
  import { laptopGateStage } from "../lib/ui/laptop-gate";
  import ListenButton from "../lib/ui/ListenButton.svelte";
  import ListenLine from "../lib/ui/ListenLine.svelte";
  import { monitorMore } from "../lib/ui/monitor-more";
  import RestoredCard from "../lib/ui/RestoredCard.svelte";
  import { CONNECTION_PATH_KEY, MB_PER_NIGHT_PER_KBPS } from "../lib/ui/night-choices";
  import SensitivityControl from "../lib/ui/SensitivityControl.svelte";
  import SoundGate from "../lib/ui/SoundGate.svelte";
  import SoundStrip from "../lib/ui/SoundStrip.svelte";
  import RenameDialog from "../lib/ui/RenameDialog.svelte";
  import StopDialog from "../lib/ui/StopDialog.svelte";
  import TalkButton from "../lib/ui/TalkButton.svelte";
  import TalkStatus from "../lib/ui/TalkStatus.svelte";
  import type { TalkHint } from "../lib/ui/talk-view";
  import BlackScreen from "../lib/ui/BlackScreen.svelte";
  import {
    canRequestSilence,
    connectionName,
    fullScreenOf,
    headlineOf,
    linkWarningOf,
    pruneDismissed,
    silenceNotes,
    silenceStateKey,
    stripStateOf,
    type FullScreenKind,
  } from "../lib/ui/parent-view";
  import { testAlertRequested } from "../lib/ui/test-alert-request";
  import { everySecond } from "../lib/ui/ticker";
  import BatteryAlertScreen from "./BatteryAlertScreen.svelte";
  import LinkAlarmScreen from "./LinkAlarmScreen.svelte";
  import NoiseAlertScreen from "./NoiseAlertScreen.svelte";
  import TestAlertScreen from "./TestAlertScreen.svelte";
  import { durationBetween } from "../lib/time";

  const controller = useController();
  const router = useRouter();
  const { app, parent, settings, soundUnlocked, webTalk } = controller;
  // The one connection of this session (the web keeps one in-memory pairing).
  const connection = $derived($app.connections[0] ?? null);

  // ---- full screens ----------------------------------------------------------------------

  let dismissed = $state<ReadonlySet<FullScreenKind>>(new Set());
  $effect(() => {
    const before = untrack(() => dismissed);
    const after = pruneDismissed($parent, before);
    if (after !== before) dismissed = after;
  });
  const fullScreen = $derived(fullScreenOf($parent, dismissed));

  // An alert replaces the black screen at once; it stays off afterwards, the parent is awake now.
  $effect(() => {
    if (fullScreen !== null) blackOpen = false;
  });

  function dismiss(kind: FullScreenKind): void {
    dismissed = new Set(dismissed).add(kind);
  }

  // What catches the eye while a full screen is up and the page is not in front: the tab title
  // flashes and, when the user allowed it, a system notification appears. The alert sound itself
  // is the platform layer's job.
  const away = $derived.by((): { title: MessageKey; body: MessageKey } | null => {
    switch (fullScreen) {
      case "noise":
        return { title: "native.notif.noiseTitle", body: "native.notif.noiseText" };
      case "test_alert":
        return { title: "native.notif.noiseTestTitle", body: "native.notif.noiseTestText" };
      case "link_lost":
        return { title: "native.notif.linkLostTitle", body: "native.notif.linkLostText" };
      case "baby_stopped":
        return { title: "native.notif.peerStoppedTitle", body: "native.notif.peerStoppedText" };
      case "battery_critical":
        return {
          title: "native.notif.batteryCriticalTitle",
          body: "native.notif.batteryCriticalText",
        };
      case "needs_pairing":
        return { title: "native.ui.linkAlarm.needsPairing.title", body: "core.pairingKeyMismatch" };
      case null:
        return null;
    }
  });
  $effect(() => {
    if (!away) return;
    const title = $t(away.title);
    const body = $t(away.body, { percent: untrack(() => $parent.peer.batteryPct ?? 0) });
    const stopFlash = flashTitle(document, title);
    const closeNote = notifyAway(browserNotifications(window), document, {
      title,
      body,
      tag: "guardedsleep-alert",
    });
    return () => {
      stopFlash();
      closeNote();
    };
  });

  // ---- laptop checks (local mode only) ---------------------------------------------------

  // A laptop parent plays the test tone and needs the user's confirmation, then waits for a working
  // path to the baby device, before the screen says monitoring started. Once started it stays
  // started: later link trouble is the core's alarm, not a reason to bring the gate back.
  const localMode = controller.localMode;
  let tonePlayed = $state(false);
  let toneNotHeard = $state(false);
  let toneConfirmed = $state(false);
  let laptopStarted = $state(false);
  const gateStage = $derived(
    laptopStarted ? "ready" : laptopGateStage({ localMode, toneConfirmed, link: $parent.link }),
  );
  $effect(() => {
    if (localMode && gateStage === "ready") laptopStarted = true;
  });

  function playTone(): void {
    controller.testAlarmTone($settings.connectionAlarmTone);
    tonePlayed = true;
  }

  function toneAnswer(heard: boolean): void {
    controller.stopAlarmTone();
    tonePlayed = false;
    toneNotHeard = !heard;
    toneConfirmed = heard;
  }

  onDestroy(() => {
    if (localMode) controller.stopAlarmTone();
  });

  // ---- monitor ---------------------------------------------------------------------------

  const connected = $derived($parent.link.phase === "connected");
  const headline = $derived(headlineOf($parent, $everySecond));
  const linkWarning = $derived(linkWarningOf($parent.link, $everySecond.elapsedMs));
  const linkWarned = $derived(linkWarning !== null);
  // On the document, so the page behind the monitor and the status bar are tinted too.
  $effect(() => {
    if (!linkWarned) return;
    document.documentElement.setAttribute("data-link-warning", "");
    return () => document.documentElement.removeAttribute("data-link-warning");
  });
  // The one line that says what this device does now; derived in `status-line.ts`, only worded here.
  const statusLine = $derived(
    statusLineOf($parent, $settings.defaultAlertSetting, $everySecond.wallMs),
  );
  const statusLineText = $derived.by((): string | null => {
    const line = statusLine;
    if (line === null) return null;
    const clock = (ms: number): string => formatClock(ms, $locale);
    switch (line.kind) {
      case "at_once":
        return $t("native.ui.statusLine.atOnce");
      case "screen_only":
        return $t("native.ui.statusLine.screenOnly");
      case "custom":
        return $t("native.ui.statusLine.custom", { alerts: alertStateLine(line.setting, $t) });
      case "paused":
        return $t("native.ui.pause.quietUntil", { time: clock(line.untilWallMs) });
      case "gentle":
        return $t("native.ui.pause.gentleNote", { time: clock(line.untilWallMs) });
      case "other_child": {
        const name = line.name ?? $t("webScreens.parent.otherParent");
        if (line.mode === "stay") return $t("webScreens.parent.otherStay", { name });
        return line.untilWallMs === null
          ? $t("webScreens.parent.otherVisit", { name })
          : $t("webScreens.parent.otherVisitUntil", { name, time: clock(line.untilWallMs) });
      }
      case "child_end":
        return childEndText(line.end, line.name);
      case "listening":
        return $t("native.ui.statusLine.listening");
      case "noise_now":
        return $t("native.ui.statusLine.noiseNow");
    }
  });
  const CHILD_END_KEY = {
    ended: "webScreens.parent.childEnded",
    unconfirmed: "webScreens.parent.childUnconfirmed",
    lost: "webScreens.parent.childLost",
  } as const satisfies Record<ChildEndKind, MessageKey>;
  function childEndText(end: ChildEndKind, name: string | null): string {
    if (end === "lost" && name === null) return $t("webScreens.parent.childLostNoName");
    return $t(CHILD_END_KEY[end], { name: name ?? $t("webScreens.parent.otherParent") });
  }
  // On screen the state words lead and the time stands below; the black screen keeps one sentence.
  const stateWords = $derived.by((): { words: string; since: string } | null => {
    const key =
      headline.kind === "all_quiet"
        ? "native.ui.parent.allQuiet"
        : headline.kind === "room_active"
          ? "native.ui.parent.roomActive"
          : headline.kind === "sound_since"
            ? "native.ui.parent.soundDetected"
            : null;
    if (key === null || !("sinceWallMs" in headline)) return null;
    const time = formatClock(headline.sinceWallMs, $locale);
    return { words: $t(key), since: $t("native.ui.noiseAlert.counterLabel", { time }) };
  });
  const headlineText = $derived.by(() => {
    const clock = (ms: number): string => formatClock(ms, $locale);
    switch (headline.kind) {
      case "all_quiet":
        return $t("native.ui.parent.allQuietSince", { time: clock(headline.sinceWallMs) });
      case "room_active":
        return $t("native.ui.parent.roomActiveSince", { time: clock(headline.sinceWallMs) });
      case "sound_since":
        return $t("native.ui.parent.soundSince", { time: clock(headline.sinceWallMs) });
      case "sound_at":
        return $t("native.ui.parent.soundAt", {
          time: clock(headline.atWallMs),
          duration: formatDuration($t, headline.durationMs),
        });
      case "last_heard":
        return $t("native.ui.parent.lastHeard", { time: clock(headline.atWallMs) });
      case "cant_hear":
        return $t("native.ui.monitor.cantHear");
      case "no_contact":
        return $t("native.ui.parent.noContactYet");
      case "monitoring":
        return $t("native.ui.parent.monitoringNow");
    }
  });

  const notes = $derived(silenceNotes($parent.peer, $t));
  const stripState = $derived(
    stripStateOf(connected, $parent.peer.micSilent === true, $parent.levelKnown),
  );
  const stripLabel = $derived.by(() => {
    switch (stripState) {
      case "offline":
      case "unknown":
        return $t("native.ui.monitor.noSound");
      case "mic_silent":
        return $t("native.ui.monitor.micSilentStrip");
      case "live":
        return $t("native.ui.parent.meterA11y", { level: $t(levelWordKey($parent.level)) });
    }
  });
  // "Monitoring for 1 h 27 min": from the run start the platform reports, while connected.
  const monitoringFor = $derived(
    connected && $parent.monitoringSinceElapsedMs !== null
      ? formatDurationWords(
          $t,
          durationBetween($parent.monitoringSinceElapsedMs, $everySecond.elapsedMs),
        )
      : null,
  );

  const pauseActive = $derived(
    $parent.pause !== null && $parent.pause.untilWallMs > $everySecond.wallMs,
  );

  // A tap says "Watching."; otherwise the open gentle start or the breakthrough names itself.
  const pauseEndedNoteText = $derived.by((): string => {
    const gentleUntil = $parent.softWindowUntilWallMs;
    if ($parent.pauseEndedByTap) return $t("native.ui.pause.watchingNote");
    if (gentleUntil !== null && gentleUntil > $everySecond.wallMs) {
      return $t("native.ui.pause.gentleNote", { time: formatClock(gentleUntil, $locale) });
    }
    return $t("native.ui.pause.breakthroughNote");
  });

  const missedText = $derived.by(() => {
    const m = $parent.missed;
    if (m === null) return null;
    const end = m.endWallMs ?? $everySecond.wallMs;
    const args = {
      start: formatClock(end - m.downMs, $locale),
      end: formatClock(end, $locale),
    };
    if (m.count === null || !m.complete) {
      // A first-trust report has no gap, so both clock times match: name the time once.
      return args.start === args.end
        ? $t("native.ui.missed.unknownAt", { time: args.end })
        : $t("native.ui.missed.unknown", args);
    }
    if (m.count === 0) return $t("native.ui.missed.none");
    return $t("native.ui.missed.some", {
      ...args,
      count: m.count,
      level: $t(levelWordKey(m.loudest ?? 0)),
    });
  });

  // The first tap or key press on any control of the monitor is the user gesture that unlocks the
  // alert sound; the control still does its own job.
  function unlockOnFirstTap(): void {
    if (!$soundUnlocked) controller.unlockSound();
  }

  function unlockSound(): void {
    controller.unlockSound();
    // The same tap is the moment to ask for notifications; nothing changes if the user declines.
    void askForNotifications(browserNotifications(window));
  }

  // ---- talk-back permission step ---------------------------------------------------------

  // The microphone is asked for in a step of its own before the first talk, never during a hold.
  let permissionOpen = $state(false);
  $effect(() => {
    permissionOpen = $parent.talkPermission !== "none";
  });

  // ---- sheets ----------------------------------------------------------------------------

  let probeOpen = $state(false);
  // Settings › Alerts is the one entry of the test alert and sends the parent back here with it.
  $effect(() => {
    if ($testAlertRequested) {
      testAlertRequested.set(false);
      probeOpen = true;
    }
  });
  let moreOpen = $state(false);
  monitorMore.set(() => {
    // The bar is outside the monitor, so its tap would not reach the first-tap unlock.
    unlockOnFirstTap();
    moreOpen = true;
  });
  onDestroy(() => monitorMore.set(null));
  let stopOpen = $state(false);
  let renameOpen = $state(false);
  let blackOpen = $state(false);
  let helpOpen = $state(false);
  let questionOpen = $state(false);
  let localOnly = $state(false);
  let awaitingTest = $state(false);

  let talkHint = $state<TalkHint | null>(null);

  function runTest(): void {
    probeOpen = false;
    localOnly = !connected;
    controller.requestTestAlert();
    // Connected: the baby device answers with a test alert, whose full screen ends the test.
    // Not connected: only this device sounded, so the question comes at once.
    if (connected) awaitingTest = true;
    else questionOpen = true;
  }

  // The question "Did you hear and feel it?" follows the test alert screen.
  let sawTestScreen = false;
  $effect(() => {
    const onTestScreen = fullScreen === "test_alert";
    if (onTestScreen) sawTestScreen = true;
    else if (sawTestScreen && awaitingTest) {
      sawTestScreen = false;
      awaitingTest = false;
      questionOpen = true;
    }
  });

  function answer(heard: boolean): void {
    questionOpen = false;
    controller.reportTestResult(heard);
  }

  function stop(): void {
    stopOpen = false;
    controller.stopMonitoring();
    router.navigate("/");
  }

  const steps: MessageKey[] = [
    "native.ui.help.reconnect.step1",
    "native.ui.help.reconnect.step2",
    "native.ui.help.reconnect.step3",
  ];
</script>

{#if fullScreen === "noise"}
  <NoiseAlertScreen onclose={() => dismiss("noise")} />
{:else if fullScreen === "test_alert"}
  <TestAlertScreen onclose={() => dismiss("test_alert")} />
{:else if fullScreen === "battery_critical"}
  <BatteryAlertScreen onok={() => dismiss("battery_critical")} />
{:else if fullScreen !== null}
  <LinkAlarmScreen kind={fullScreen} onok={() => dismiss(fullScreen)} />
{:else}
  <!-- svelte-ignore a11y_no_static_element_interactions -- not a control: it only watches for the
       first tap on any control, which browsers need as the user gesture that unlocks audio -->
  <div
    class="gs-screen gs-screen--monitor"
    data-screen="parent_monitor"
    onpointerdowncapture={unlockOnFirstTap}
    onkeydowncapture={unlockOnFirstTap}
  >
    <!-- Two wrappers for the wide window's two columns; below 960 px they are `display: contents`,
         so the phone layout stays one column in this DOM order. -->
    <div class="gs-monitor__main">
      <!-- Tool row: the DOM order is the tab order (black screen, then settings); the gear is
         laid out first and stays fixed. The alert setting chip sits under it. -->
      <div class="gs-tools" data-testid="parent_tools">
        <button
          type="button"
          class="gs-chip-btn"
          data-testid="parent_black_open"
          onclick={() => (blackOpen = true)}
        >
          <Glyph name="cover" />
          <span>{$t("webScreens.blackScreen.open")}</span>
        </button>
        <button
          type="button"
          class="gs-icon-btn gs-tools__gear"
          data-testid="settings_gear"
          aria-label={$t("native.ui.common.settings")}
          onclick={() => router.navigate("/settings")}
        >
          <Glyph name="settings" />
        </button>
      </div>

      {#if statusLine?.kind === "other_child"}
        <div class="gs-status-line" role="status" data-testid="other_child_state">
          <p>{statusLineText}</p>
          <Button
            variant="text"
            testid="other_child_alerts_on"
            onclick={() => controller.alertsOn()}
          >
            {$t("webScreens.parent.alertsOn")}
          </Button>
        </div>
      {:else if statusLine?.kind === "child_end"}
        <p class="gs-status-line" role="status" data-testid="other_child_note">{statusLineText}</p>
      {:else if pauseEndedNoteShows($parent, $everySecond.wallMs)}
        <p class="gs-status-line" data-testid="pause_ended_note">
          {pauseEndedNoteText}
        </p>
      {:else if statusLineText !== null}
        <p class="gs-status-line" data-testid="status_line">{statusLineText}</p>
      {/if}

      {#if linkWarning !== null}
        <div class="gs-link-warning" data-testid="parent_warning">
          <p class="gs-link-warning__line">
            <Glyph name="alert" />
            <span data-testid="parent_warning_line">{$t("native.ui.connAlert.cantHear")}</span>
          </p>
          <h2 class="gs-link-warning__headline">
            <Glyph name="linkOff" />
            <span data-testid="parent_warning_headline">{$t("native.ui.status.noConnection")}</span>
          </h2>
          <p data-testid="parent_warning_duration">{formatDurationWords($t, linkWarning)}</p>
        </div>
      {/if}

      <BannerStack ontest={() => (probeOpen = true)} />
      <LinkLines />

      {#if $parent.restoredAfterMs !== null}
        <!-- Until OK: the card never dismisses itself, a new outage replaces it. -->
        <RestoredCard restoredAfterMs={$parent.restoredAfterMs} />
      {:else if missedText}
        <Card tone="variant" testid="card_missed_events">
          <p>{missedText}</p>
          <Button variant="text" onclick={() => controller.dismissMissedEvents()}>
            {$t("webShell.dismiss")}
          </Button>
        </Card>
      {/if}

      {#if !$soundUnlocked}
        <!-- Browsers keep audio locked until a tap: the gate covers the monitor (the status bar
           above and the dock below stay), and the first tap on any control also unlocks. -->
        <SoundGate onunlock={unlockSound} />
      {:else if gateStage !== "ready"}
        <LaptopParentGate
          stage={gateStage}
          played={tonePlayed}
          notHeard={toneNotHeard}
          onplay={playTone}
          onheard={() => toneAnswer(true)}
          onnotheard={() => toneAnswer(false)}
        />
      {:else}
        {#if localMode}
          <Card tone="variant" testid="laptop_started">
            <p role="status">{$t("webScreens.laptop.started")}</p>
            <p data-testid="laptop_power_note">{$t("webScreens.laptop.powerNote")}</p>
          </Card>
        {/if}
        <div class="gs-hero">
          <h1
            tabindex="-1"
            data-route-heading
            class="gs-headline"
            data-testid={headline.kind === "room_active" ? "room_activity" : "parent_headline"}
          >
            {stateWords?.words ?? headlineText}
          </h1>
          {#if stateWords}
            <p class="gs-hero__since" data-testid="parent_headline_since">{stateWords.since}</p>
          {/if}
          <p class="gs-hero__sub" data-testid="monitor_monitored_name">
            {$t("native.ui.monitor.monitoring", {
              name: connectionName($app.peerName) ?? $t("native.ui.common.babyUnitDefault"),
            })}
          </p>
          {#if monitoringFor !== null}
            <p class="gs-hero__sub" data-testid="parent_monitoring_for">
              {$t("native.ui.monitor.monitoringFor", { duration: monitoringFor })}
            </p>
          {/if}
        </div>

        {#if $parent.connectionPrompt && !connected}
          <!-- The core's 5-minute question (`chain_prompt`): the status bar keeps its orange state,
             this card only asks. Keep trying restarts the chain in the core. -->
          <Card tone="variant" testid="parent_connection_prompt">
            <h2 class="gs-card__title">{$t("native.notif.promptTitle")}</h2>
            <p>{$t("native.notif.promptText")}</p>
            <p data-testid="parent_prompt_baby_hint">
              {$t("native.ui.troubleshoot.babyDeviceHint")}
            </p>
            <Button
              variant="text"
              testid="parent_prompt_keep_trying"
              onclick={() => controller.keepTrying()}
            >
              {$t("native.notif.actionKeepTrying")}
            </Button>
            <Button variant="text" testid="parent_prompt_stop" onclick={stop}>
              {$t("native.notif.actionStopMonitoring")}
            </Button>
          </Card>
        {/if}

        {#if $parent.link.phase === "connecting"}
          <!-- Wrong place: before the first connection of a run, one tap. The prompt's "Stop monitoring"
             also ends without a confirmation, like the notification action. -->
          <Button
            variant="text"
            testid="parent_choose_other_connection"
            onclick={() => {
              controller.chooseAnotherConnection();
              router.navigate("/");
            }}
          >
            {$t("native.ui.connAlert.wrongConnection")}
          </Button>
        {/if}
        {#if !connected && ($parent.link.phase === "connecting" || $parent.link.phase === "reconnecting")}
          <Button variant="text" testid="parent_help_reconnect" onclick={() => (helpOpen = true)}>
            {$t("native.ui.help.reconnect.open")}
          </Button>
        {/if}

        <SoundStrip
          level={$parent.level}
          look={stripState}
          threshold={$parent.babyThreshold}
          label={stripLabel}
          testid="parent_meter"
        />

        {#if $parent.reReportCue}
          <!-- A re-report of the running event: neutral, polite, gone after a few seconds. -->
          <p class="gs-meta" role="status" data-testid="rereport_cue">
            {$t("webScreens.parent.rereportCue")}
          </p>
        {/if}

        {#if connected || $settings.lastTestWallMs !== null}
          <p class="gs-meta" data-testid="parent_meta">
            {#if connected}
              <span data-testid="parent_silence_state">{$t(silenceStateKey($parent.peer))}</span>
              {#if $parent.peer.silence === "silent" && !$parent.peer.isWebClient}
                <!-- One line wherever Quiet mode shows (`device-setup` "Quiet mode explanation"); a
                   browser baby reports its silence as unknown and shows none. -->
                <span data-testid="quiet_explainer">{$t("native.ui.silence.explainer")}</span>
              {/if}
              <span data-testid="parent_silence_caveat">{$t(notes.caveatKey)}</span>
              {#if notes.nextAlarm !== null}
                <span data-testid="parent_silence_next_alarm">{notes.nextAlarm}</span>
              {/if}
            {/if}
            {#if $settings.lastTestWallMs !== null}
              <span data-testid="parent_last_test">
                {$t("native.ui.monitor.alertsTested", {
                  time: formatClock($settings.lastTestWallMs, $locale),
                })}
              </span>
            {/if}
          </p>
        {/if}

        {#if $parent.otherParent !== null}
          <!-- A quiet line: it never changes the ambient bar, which shows this parent's own link. -->
          <p class="gs-meta" data-testid="other_parent_line">
            {$t(
              $parent.otherParent === "connected"
                ? "native.ui.monitor.otherParentConnected"
                : "native.ui.monitor.otherParentAbsent",
            )}
          </p>
        {/if}
      {/if}

      <SensitivityControl />

      <div class="gs-fill"></div>

      {#if connected && !$settings.talkCoachSeen}
        <Card tone="variant" testid="coach_talk">
          <p>{$t("webScreens.talk.coach")}</p>
          <Button
            variant="text"
            testid="coach_talk_dismiss"
            onclick={() => controller.dismissTalkCoach()}
          >
            {$t("native.ui.common.ok")}
          </Button>
        </Card>
      {/if}
    </div>

    <div class="gs-monitor__side">
      <TalkStatus
        talk={$parent}
        web={$webTalk}
        nowMs={$everySecond.elapsedMs}
        hint={talkHint}
        onkeeplisten={() => controller.setListen("on")}
      />

      <div class="gs-dock">
        {#if $parent.listen === "on" && $parent.listenUntilElapsedMs !== null}
          <ListenLine
            untilElapsedMs={$parent.listenUntilElapsedMs}
            nowMs={$everySecond.elapsedMs}
            onextend={() => controller.extendListen()}
            onstop={() => controller.setListen("off")}
          />
        {/if}
        <div class="gs-dock__row">
          <div class="gs-dock__cell">
            <ListenButton
              enabled={connected}
              on={$parent.listen === "on"}
              variant="dock"
              onstart={() => controller.setListen("on")}
              onstop={() => controller.setListen("off")}
              testid="parent_listen"
            />
          </div>
          <div class="gs-dock__cell">
            <TalkButton
              talk={$parent}
              web={$webTalk}
              nowMs={$everySecond.elapsedMs}
              nowWallMs={$everySecond.wallMs}
              bind:hint={talkHint}
              onpress={() => controller.setTalk(true)}
              onrelease={() => controller.setTalk(false)}
            />
          </div>
        </div>
        <button
          type="button"
          class="gs-quiet"
          data-paused={pauseActive || undefined}
          data-urgent={$parent.noiseAlertActive || undefined}
          data-testid="alert_pause_button"
          aria-pressed={pauseActive}
          onclick={() => {
            if (!pauseActive) controller.startPause();
          }}
        >
          <Glyph name="pauseZ" />
          {pauseActive && $parent.pause
            ? $t("native.ui.pause.quietUntil", {
                time: formatClock($parent.pause.untilWallMs, $locale),
              })
            : $t("native.ui.pause.chip")}
        </button>
        <!-- The one Stop entry: always in view and outlined, so it is secondary to Listen, Talk and
           Quiet; it only opens the confirmation. -->
        <Button
          variant="outline-danger"
          block
          testid="parent_stop"
          onclick={() => (stopOpen = true)}
        >
          {$t("native.ui.parent.stop")}
        </Button>
      </div>
    </div>
    <BlackScreen bind:open={blackOpen} statusText={headlineText} />
  </div>
{/if}

<Dialog
  status
  bind:open={permissionOpen}
  title={$t("webScreens.talk.permissionTitle")}
  testid="parent_talk_permission_sheet"
  onclose={() => controller.dismissTalkPermission()}
>
  {#if $parent.talkPermission === "just_granted"}
    <p>{$t("webScreens.talk.permissionDone")}</p>
  {:else if $parent.talkPermission === "refused"}
    <p>{$t("webScreens.talk.permissionRefused")}</p>
  {:else}
    <p>{$t("webScreens.talk.permissionBody")}</p>
  {/if}
  {#snippet actions()}
    {#if $parent.talkPermission === "needed"}
      <Button
        variant="text"
        testid="parent_talk_permission_cancel"
        onclick={() => controller.dismissTalkPermission()}
      >
        {$t("native.ui.common.cancel")}
      </Button>
      <Button
        testid="parent_talk_permission_allow"
        onclick={() => controller.requestTalkPermission()}
      >
        {$t("webScreens.talk.permissionAllow")}
      </Button>
    {:else}
      <Button testid="parent_talk_permission_ok" onclick={() => controller.dismissTalkPermission()}>
        {$t("native.ui.common.ok")}
      </Button>
    {/if}
  {/snippet}
</Dialog>

<Dialog status bind:open={probeOpen} title={$t("native.ui.probe.title")} testid="sheet_probe">
  <p>{$t("native.ui.probe.body")}</p>
  {#snippet actions()}
    <Button variant="text" onclick={() => (probeOpen = false)}>
      {$t("native.ui.common.cancel")}
    </Button>
    <Button testid="sheet_probe_run" onclick={runTest}>{$t("native.ui.probe.run")}</Button>
  {/snippet}
</Dialog>

<Dialog
  status
  bind:open={questionOpen}
  title={$t("native.ui.probe.question")}
  testid="sheet_probe_question"
>
  {#if localOnly}<p>{$t("native.ui.probe.localOnly")}</p>{/if}
  {#snippet actions()}
    <Button variant="text" testid="sheet_probe_no" onclick={() => answer(false)}>
      {$t("native.ui.common.no")}
    </Button>
    <Button testid="sheet_probe_yes" onclick={() => answer(true)}>
      {$t("native.ui.common.yes")}
    </Button>
  {/snippet}
</Dialog>

<Dialog
  status
  bind:open={helpOpen}
  title={$t("native.ui.help.reconnect.title")}
  testid="sheet_help_reconnect"
>
  {#if $parent.link.causeHint === "peer_absent"}
    <!-- Before the first connection the core knows why: the baby device is not online. -->
    <p data-testid="help_reconnect_cause">{$t("native.ui.connAlert.cause.peerAbsent.line")}</p>
  {/if}
  {#if $parent.link.causeHint === "peer_absent" || $parent.link.placesTaken}
    <p data-testid="help_ask_to_join">{$t("native.ui.troubleshoot.askToJoin")}</p>
  {/if}
  {#if $parent.connectionPrompt}
    <p data-testid="help_baby_hint">{$t("native.ui.troubleshoot.babyDeviceHint")}</p>
  {/if}
  <ol>
    {#each steps as step (step)}
      <li>{$t(step)}</li>
    {/each}
  </ol>
  {#snippet actions()}
    <Button variant="text" onclick={() => (helpOpen = false)}>{$t("native.ui.common.ok")}</Button>
  {/snippet}
</Dialog>

<Dialog status bind:open={moreOpen} title={$t("native.ui.common.more")} testid="sheet_more">
  <div class="gs-stack gs-stack--tight">
    {#if $parent.connectionPath !== null}
      <p class="gs-hint" data-testid="diag_connection_path" data-path={$parent.connectionPath}>
        {$t(CONNECTION_PATH_KEY[$parent.connectionPath])}
      </p>
    {/if}
    {#if connected}
      <!-- The core decides whether a place opens: it opens a window for a saved parent device. -->
      <Button
        variant="outline"
        block
        testid="parent_let_another_join"
        onclick={() => {
          moreOpen = false;
          controller.letAnotherParentJoin();
        }}
      >
        {$t("native.ui.connections.letAnotherJoin")}
      </Button>
    {/if}
    {#if $parent.link.rttMs !== null}
      <p class="gs-hint" data-testid="diag_rtt">
        {$t("native.ui.linkDiagnostics.rtt", { milliseconds: $parent.link.rttMs })}
      </p>
    {/if}
    {#if $parent.peer.sendLeakKbps !== null && $parent.peer.sendLeakKbps > 0}
      <p class="gs-hint" data-testid="diag_send_leak">
        {$t("native.ui.linkDiagnostics.sendLeak", {
          megabytes: Math.round($parent.peer.sendLeakKbps * MB_PER_NIGHT_PER_KBPS),
        })}
      </p>
    {/if}
    {#if connection}
      <Button
        variant="outline"
        block
        testid="monitor_more_rename"
        onclick={() => {
          moreOpen = false;
          renameOpen = true;
        }}
      >
        {$t("native.ui.monitor.renameThis")}
      </Button>
    {/if}
  </div>
  {#snippet actions()}
    <Button variant="text" onclick={() => (moreOpen = false)}
      >{$t("native.ui.common.cancel")}</Button
    >
  {/snippet}
</Dialog>

{#if connection}
  <RenameDialog
    status
    bind:open={renameOpen}
    current={connection.name ?? $t("native.ui.common.babyUnitDefault")}
    onsave={(name) => controller.renameConnection("parent", connection.id, name)}
  />
{/if}

<!-- One stop dialog on screen at a time: the connection alert brings its own. -->
{#if fullScreen === null}
  <StopDialog bind:open={stopOpen} name={connectionName($app.peerName)} onconfirm={stop} />
{/if}
