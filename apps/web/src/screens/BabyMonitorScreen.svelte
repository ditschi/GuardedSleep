<script lang="ts">
  import { useController, type LinkUi } from "../lib/contract";
  import type { MessageKey } from "../lib/i18n/keys";
  import { locale, t } from "../lib/i18n/store";
  import { link } from "../lib/router";
  import { useRouter } from "../lib/router-context";
  import Banner from "../lib/ui/Banner.svelte";
  import Button from "../lib/ui/Button.svelte";
  import Dialog from "../lib/ui/Dialog.svelte";
  import StopDialog from "../lib/ui/StopDialog.svelte";
  import Chip from "../lib/ui/Chip.svelte";
  import { formatClock, formatDuration, levelWordKey } from "../lib/ui/format";
  import Glyph from "../lib/ui/Glyph.svelte";
  import AwayNotice from "../lib/ui/AwayNotice.svelte";
  import { askForNotifications, browserNotifications } from "../lib/ui/attention";
  import {
    KIOSK_ATTENTION_KEY,
    kioskAttention,
    kioskMarkShape,
    PARENT_CHIP,
    kioskStatusLine,
  } from "../lib/ui/kiosk";
  import KioskMark from "../lib/ui/KioskMark.svelte";
  import KeepAwakeNotice from "../lib/ui/KeepAwakeNotice.svelte";
  import type { GlyphName, Tone } from "../lib/ui/glyphs";
  import Meter from "../lib/ui/Meter.svelte";
  import { babyFailureKey, coreMessageKey, isMicFailure } from "../lib/ui/messages";
  import BlackScreen from "../lib/ui/BlackScreen.svelte";
  import ScreenHeader from "../lib/ui/ScreenHeader.svelte";

  const controller = useController();
  const router = useRouter();
  const { app, baby, deviceBattery, pageGuard, settings, webTalk } = controller;

  let stopOpen = $state(false);
  let blackOpen = $state(false);

  interface StatusLook {
    key: MessageKey;
    tone: Tone;
    icon: GlyphName;
  }

  // The baby device never alerts; it says in one line whether the parent device is reachable.
  function statusOf(l: LinkUi): StatusLook {
    const reason = babyFailureKey(l.failureKey);
    if (l.phase === "failed_needs_user") {
      return {
        key: reason ?? coreMessageKey("pairing_key_mismatch") ?? "native.ui.baby.status.waiting",
        tone: "bad",
        icon: "alert",
      };
    }
    switch (l.phase) {
      case "connected":
        return { key: "native.ui.baby.status.connected", tone: "ok", icon: "link" };
      case "peer_stopped":
        return { key: "native.ui.baby.status.parentStopped", tone: "neutral", icon: "pause" };
      case "reconnecting":
      case "connecting":
        if (l.level >= 2) {
          return { key: "native.ui.baby.status.notResponding", tone: "warn", icon: "linkOff" };
        }
        return l.phase === "reconnecting"
          ? { key: "native.ui.baby.status.reconnecting", tone: "warn", icon: "refresh" }
          : { key: "native.ui.baby.status.waiting", tone: "neutral", icon: "refresh" };
      default:
        return { key: "native.ui.baby.status.waiting", tone: "neutral", icon: "refresh" };
    }
  }

  const status = $derived(statusOf($baby.link));
  // A run that could not start (microphone refused) says why, and can be tried again.
  const micFailure = $derived(isMicFailure($baby.link.failureKey));
  const failureText = $derived.by(() => {
    const key = micFailure ? babyFailureKey($baby.link.failureKey) : null;
    return key === null ? null : $t(key);
  });

  // The dim status line and the shape-coded mark (`connection-status` "Baby status line", "Baby unit
  // edge indicator"): always visible while monitoring, hidden during a talk.
  const connection = $derived($app.connections.find((c) => c.selected)?.name ?? null);
  const statusLine = $derived(kioskStatusLine($t, $baby.link, status.key, connection));
  const chip = $derived(PARENT_CHIP[$baby.parentChip]);
  const markShape = $derived(kioskMarkShape($baby.link));
  const attention = $derived(kioskAttention($deviceBattery, $baby.chargerSeen));

  const batteryText = $derived.by(() => {
    const b = $deviceBattery;
    if (b === null) return null;
    return b.charging === true
      ? $t("native.ui.baby.batteryCharging", { percent: b.pct })
      : $t("native.ui.baby.battery", { percent: b.pct });
  });

  const lastTalkText = $derived.by(() => {
    const last = $baby.lastTalk;
    if (last === null) return null;
    return $t("webScreens.talk.babyLastTalk", {
      name: last.name === "" ? $t("native.ui.common.parentUnitDefault") : last.name,
      time: formatClock(last.atWallMs, $locale),
      duration: formatDuration($t, last.durationMs),
    });
  });

  // "Connected to {name}" with a way out for a device that is not the user's (`device-setup`).
  const parentName = $derived($baby.parentName === "" ? null : $baby.parentName);
  let notMineOpen = $state(false);

  function forgetNotMine(): void {
    notMineOpen = false;
    controller.forgetPairing();
    router.navigate("/");
  }

  function openBlack(): void {
    blackOpen = true;
    // A tap is the moment to ask for notifications; nothing changes if the user declines.
    void askForNotifications(browserNotifications(window));
  }

  function stop(): void {
    stopOpen = false;
    controller.stopMonitoring();
    router.navigate("/");
  }
</script>

<div class="gs-screen" data-screen="baby_monitor">
  <ScreenHeader title={$t("native.ui.common.babyUnitDefault")}>
    {#snippet actions()}
      <a
        class="gs-icon-btn"
        href="/settings"
        use:link={router}
        data-testid="settings_gear"
        aria-label={$t("layout.settingsAria")}
      >
        <Glyph name="settings" />
      </a>
    {/snippet}
  </ScreenHeader>

  {#if !$baby.parentTalking}
    <KioskMark
      shape={markShape}
      attention={attention !== null}
      split={$baby.parentChip === "not_monitoring"}
    />
    <p class="gs-kiosk-chip" data-chip={$baby.parentChip} data-testid={chip.id}>
      <span class="gs-kiosk-chip__dot" aria-hidden="true"></span>
      <span>{$t(chip.key)}</span>
    </p>
    <div class="gs-kiosk-status" data-testid="baby_kiosk_status_line">
      <p>
        <Glyph name={status.icon} />
        <span data-testid="baby_kiosk_status">{statusLine}</span>
      </p>
      {#if attention !== null && $deviceBattery !== null}
        <p>
          <Glyph name="battery" />
          <span data-testid="baby_kiosk_attention">
            {$t(KIOSK_ATTENTION_KEY[attention], { percent: $deviceBattery.pct })}
          </span>
        </p>
      {/if}
    </div>
  {/if}

  <section class="gs-status-card" data-tone={status.tone} aria-live="polite">
    <div class="gs-status-card__head">
      <Glyph name={status.icon} />
      <h1 tabindex="-1" data-route-heading data-testid="baby_status" data-state={$baby.link.phase}>
        {$t(status.key)}
      </h1>
    </div>
    {#if $baby.link.phase === "peer_stopped"}
      <p class="gs-muted" data-testid="baby_parent_stopped_waiting">
        {$t("native.ui.baby.status.parentStoppedWaiting")}
      </p>
    {/if}
    <p class="gs-muted" data-testid="baby_monitoring_line">{$t("native.ui.baby.monitoring")}</p>
    {#if $baby.parentName !== null}
      <p class="gs-muted" data-testid="baby_connected_to">
        {parentName === null
          ? $t("native.ui.kiosk.connectedToDefault")
          : $t("native.ui.kiosk.connectedTo", { name: parentName })}
      </p>
      <Button variant="text" testid="baby_not_my_device" onclick={() => (notMineOpen = true)}>
        {$t("webScreens.baby.notMyDevice")}
      </Button>
    {/if}
    {#if $baby.parentListening}
      <p class="gs-muted" data-testid="baby_listening">{$t("native.ui.baby.parentListening")}</p>
    {/if}
  </section>

  {#if $baby.parentTalking}
    <p class="gs-muted" role="status" data-testid="baby_talking">
      <Glyph name="mic" />
      {$t("webScreens.talk.babyTalking")}
    </p>
  {/if}
  {#if $webTalk.soundSuspended}
    <Button variant="tonal" testid="baby_sound_off" onclick={() => controller.unlockSound()}>
      <Glyph name="sound" />
      {$t("webScreens.talk.babySoundOff")}
    </Button>
  {/if}
  {#if lastTalkText}
    <p class="gs-muted" data-testid="baby_last_talk">{lastTalkText}</p>
  {/if}

  {#if $app.microphoneNeeded}
    <div class="gs-stack gs-fill-width">
      <Banner tone="warn" message={$t("native.ui.baby.micMissing")} testid="baby_mic_needed" />
      <Button variant="tonal" testid="baby_mic_allow" onclick={() => controller.allowMicrophone()}>
        {$t("native.ui.common.allow")}
      </Button>
    </div>
  {/if}
  {#if failureText}
    <div class="gs-stack gs-stack--tight">
      <Banner tone="bad" message={failureText} testid="baby_failure" />
      <Button variant="tonal" testid="baby_retry" onclick={() => controller.startMonitoring()}>
        {$t("native.ui.common.tryAgain")}
      </Button>
    </div>
  {/if}

  <AwayNotice />
  <KeepAwakeNotice />

  {#if $baby.securityWarning}
    <Banner tone="bad" message={$t("core.unknownParentAttempt")} testid="baby_security_warning" />
  {/if}

  {#if $baby.quietSendMegabytes !== null}
    <div class="gs-stack gs-stack--tight" data-testid="quiet_send_notice">
      <Banner
        tone="warn"
        message={`${$t("native.ui.quietSend.title")}. ${$t("native.ui.quietSend.body", { megabytes: $baby.quietSendMegabytes })}`}
        dismissLabel={$t("webShell.dismiss")}
        onDismiss={() => controller.dismissQuietSend()}
      />
    </div>
  {/if}

  {#if $baby.micSilent}
    <Banner tone="warn" message={$t("native.ui.baby.micSilent")} testid="baby_mic_silent" />
  {/if}

  <div class="gs-meter-block">
    <span>{$t("native.ui.baby.micLevel")}</span>
    <Meter
      compact
      level={$baby.micLevel}
      threshold={$baby.threshold}
      label={$t("native.ui.parent.meterA11y", { level: $t(levelWordKey($baby.micLevel)) })}
      testid="baby_mic_level"
    />
  </div>

  <div class="gs-chip-row">
    {#if batteryText}
      <Chip icon="battery" label={batteryText} testid="baby_battery" />
    {/if}
    <Chip icon="info" label={$t("webScreens.baby.quietUnknown")} testid="baby_silence" />
    {#if $pageGuard.wakeLock === "held"}
      <Chip
        tone="ok"
        icon="sun"
        label={$t("webScreens.guard.wakeLockHeld")}
        testid="baby_wake_lock"
      />
    {/if}
  </div>

  <div class="gs-checklist" data-testid="baby_keep_awake">
    <div>
      <Glyph name="info" />
      <span>{$t("webScreens.baby.keepAwake")}</span>
    </div>
    <div>
      <Glyph name="info" />
      <span>{$t("webScreens.baby.keepSilent")}</span>
    </div>
    <div>
      <Glyph name="sound" />
      <span data-testid="baby_talk_volume_hint">{$t("webScreens.talk.babyVolumeHint")}</span>
    </div>
    {#if $settings.talkBackEnabled}
      <div>
        <Glyph name="mic" />
        <span data-testid="baby_talk_checklist">{$t("webScreens.talk.babyChecklist")}</span>
      </div>
    {/if}
  </div>

  <div class="gs-fill"></div>

  <Button variant="tonal" block size="large" testid="baby_black_open" onclick={openBlack}>
    <Glyph name="cover" />
    {$t("webScreens.blackScreen.open")}
  </Button>

  <!-- The one Stop entry, right below the primary lock action; the confirmation is the accidental-tap guard. -->
  <Button variant="outline-danger" block testid="baby_stop" onclick={() => (stopOpen = true)}>
    {$t("native.ui.baby.stop")}
  </Button>
</div>

<BlackScreen
  bind:open={blackOpen}
  statusText={$t(status.key)}
  talkingText={$baby.parentTalking ? $t("webScreens.talk.babyTalking") : null}
  {lastTalkText}
  soundOffText={$webTalk.soundSuspended ? $t("webScreens.talk.babySoundOff") : null}
  onsoundon={() => controller.unlockSound()}
/>

<Dialog
  bind:open={notMineOpen}
  title={$t("native.ui.forget.titleParentDefault")}
  testid="dialog_forget"
>
  <p>{$t("native.ui.forget.body")}</p>
  {#snippet actions()}
    <Button variant="text" testid="dialog_forget_cancel" onclick={() => (notMineOpen = false)}>
      {$t("native.ui.common.cancel")}
    </Button>
    <Button variant="danger" testid="dialog_forget_confirm" onclick={forgetNotMine}>
      {$t("native.ui.forget.confirm")}
    </Button>
  {/snippet}
</Dialog>

<StopDialog
  bind:open={stopOpen}
  status={false}
  body={$t("native.ui.stop.babyBody")}
  onconfirm={stop}
/>
