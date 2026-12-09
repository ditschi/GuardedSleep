<script lang="ts">
  import DefaultAlertSettingPicker from "../lib/ui/DefaultAlertSettingPicker.svelte";
  import SoftAlertSetting from "../lib/ui/SoftAlertSetting.svelte";
  import AdaptVolumeSetting from "../lib/ui/AdaptVolumeSetting.svelte";
  import { get } from "svelte/store";
  import {
    snapTalkVolume,
    TALK_VOLUME_MAX_PCT,
    TALK_VOLUME_MIN_PCT,
    TALK_VOLUME_STEP_PCT,
    useController,
    type AlarmToneId,
    type Theme,
    type TurnSaveError,
  } from "../lib/contract";
  import { ALARM_TONE_COPY } from "../lib/alarm-tone";
  import { ENDONYMS, isLocale, LOCALES } from "../lib/i18n/bundles";
  import type { MessageKey } from "../lib/i18n/keys";
  import { locale, t } from "../lib/i18n/store";
  import { link } from "../lib/router";
  import { useRouter } from "../lib/router-context";
  import {
    nightActive,
    withNightMode,
    withNightWindow,
    windowOf,
    type NightMode,
  } from "../lib/night-mode";
  import { localMoment, nextBoundaryWallMs } from "../lib/night-window";
  import { storeThemeSetting } from "../lib/theme";
  import Banner from "../lib/ui/Banner.svelte";
  import Button from "../lib/ui/Button.svelte";
  import Dialog from "../lib/ui/Dialog.svelte";
  import { formatClock } from "../lib/ui/format";
  import {
    NIGHT_MODE_CHOICES,
    minuteToTimeValue,
    timeValueToMinute,
  } from "../lib/ui/night-choices";
  import { connectionName } from "../lib/ui/parent-view";
  import { isSignalingUrl, sensitivityOf, thresholdOf } from "../lib/ui/sensitivity";
  import ScreenHeader from "../lib/ui/ScreenHeader.svelte";
  import OnlyLocalSetting from "../lib/ui/OnlyLocalSetting.svelte";
  import ProjectServerSection from "../lib/ui/ProjectServerSection.svelte";
  import Switch from "../lib/ui/Switch.svelte";
  import { createTicker } from "../lib/ui/ticker";

  const controller = useController();
  const router = useRouter();
  const { app, settings, lanAddress } = controller;

  // An adult opening the settings of the baby device ends the "may not be audible" warning.
  $effect(() => {
    if ($app.role === "baby") controller.talkSettingsOpened();
  });

  // Steps of 10 percent of the alarm volume, 10 to 70; "Play chime" tries the chosen one.
  let talkPct = $derived($settings.talkVolumePct);

  function chooseTalkLevel(event: Event): void {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    controller.updateSettings((s) => ({ ...s, talkVolumePct: snapTalkVolume(value) }));
  }

  const THEMES: ReadonlyArray<{ value: Theme; label: MessageKey }> = [
    { value: "dark", label: "native.ui.settings.theme.dark" },
    { value: "light", label: "native.ui.settings.theme.light" },
    { value: "system", label: "native.ui.settings.theme.system" },
  ];

  // The choice is stored by App.svelte on every settings change; this page only changes it.
  function chooseNightMode(mode: NightMode): void {
    controller.updateSettings((s) => withNightMode(s, mode));
  }

  function chooseNightTime(which: "from" | "to", event: Event): void {
    const minute = timeValueToMinute((event.currentTarget as HTMLInputElement).value);
    if (minute === null) return;
    controller.updateSettings((s) =>
      withNightWindow(
        s,
        which === "from" ? { ...windowOf(s), from: minute } : { ...windowOf(s), to: minute },
      ),
    );
  }

  // Its own ticker, not the shared `everySecond`: the status bar above counts from that one.
  const clock = createTicker(1000);

  /** "Now off · turns on at 21:00": the state and, with Automatic, the next change. */
  const nightStatus = $derived.by(() => {
    const at = localMoment($clock.wallMs);
    const active = nightActive($settings, at);
    const next =
      $settings.nightMode === "auto" ? nextBoundaryWallMs(windowOf($settings), at) : null;
    if (next === null) {
      return $t(
        active ? "native.ui.settings.night.statusOn" : "native.ui.settings.night.statusOff",
      );
    }
    return $t(
      active ? "native.ui.settings.night.statusOnUntil" : "native.ui.settings.night.statusOffUntil",
      { time: formatClock(next, $locale) },
    );
  });

  function back(): void {
    const a = $app;
    router.navigate(a.monitoring && a.role !== null ? `/${a.role}` : "/");
  }

  // ---- screen ----------------------------------------------------------------------------

  function chooseTheme(theme: Theme): void {
    controller.updateSettings((s) => ({ ...s, theme }));
    storeThemeSetting(localStorage, theme);
  }

  function chooseLanguage(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    controller.updateSettings((s) => ({ ...s, language: isLocale(value) ? value : null }));
  }

  // ---- sound detection (baby device) -----------------------------------------------------

  function chooseSensitivity(event: Event): void {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    controller.updateSettings((s) => ({ ...s, threshold: thresholdOf(value) }));
  }

  // ---- advanced: signaling addresses -----------------------------------------------------

  let confirmAdvanced = $state(false);
  // A declined warning must put the switch back: a new key rebuilds it from the setting.
  let switchKey = $state(0);
  let newUrl = $state("");
  let urlInvalid = $state(false);

  function toggleAdvanced(on: boolean): void {
    if (on) confirmAdvanced = true;
    else controller.updateSettings((s) => ({ ...s, advancedEnabled: false }));
  }

  function declineAdvanced(): void {
    confirmAdvanced = false;
    switchKey++;
  }

  function showAdvanced(): void {
    confirmAdvanced = false;
    controller.updateSettings((s) => ({ ...s, advancedEnabled: true }));
  }

  function addUrl(event: SubmitEvent): void {
    event.preventDefault();
    const url = newUrl.trim();
    if (url === "") return;
    if (!isSignalingUrl(url)) {
      urlInvalid = true;
      return;
    }
    urlInvalid = false;
    newUrl = "";
    controller.updateSettings((s) =>
      s.signalingUrls.includes(url) ? s : { ...s, signalingUrls: [...s.signalingUrls, url] },
    );
  }

  function removeUrl(url: string): void {
    controller.updateSettings((s) => ({
      ...s,
      signalingUrls: s.signalingUrls.filter((u) => u !== url),
    }));
  }

  // ---- advanced: TURN server -------------------------------------------------------------
  // The password field starts empty and is cleared after saving: the saved one is never shown.

  let turnUrl = $state(get(settings).turnUrl ?? "");
  let turnUser = $state(get(settings).turnUsername ?? "");
  let turnPass = $state("");
  let turnError = $state<TurnSaveError | null>(null);

  function saveTurn(event: SubmitEvent): void {
    event.preventDefault();
    const result = controller.setTurnServer(turnUrl, turnUser, turnPass);
    if (result === "invalid_address" || result === "invalid_credentials") {
      turnError = result;
      return;
    }
    turnError = null;
    turnPass = "";
    if (result === "cleared") turnUser = "";
  }

  function removeTurn(): void {
    controller.clearTurnServer();
    turnUrl = "";
    turnUser = "";
    turnPass = "";
    turnError = null;
  }

  // ---- forget pairing --------------------------------------------------------------------

  let forgetOpen = $state(false);
  // A blank name counts as none, so the row and the dialog fall back to the same default.
  const name = $derived(connectionName($app.peerName));
  const forgetTitle = $derived.by(() => {
    if (name !== null) return $t("native.ui.forget.title", { name });
    return $app.role === "parent"
      ? $t("native.ui.forget.titleBabyDefault")
      : $t("native.ui.forget.titleParentDefault");
  });

  const connectionDefaultKey = $derived(
    $app.role === "parent"
      ? "native.ui.common.babyUnitDefault"
      : "native.ui.common.parentUnitDefault",
  );

  function forget(): void {
    forgetOpen = false;
    controller.forgetPairing();
    router.navigate("/");
  }
</script>

<div class="gs-screen" data-screen="settings">
  <ScreenHeader onback={back} backTestid="settings_back" />

  <h1 tabindex="-1" data-route-heading data-testid="settings_title">
    {$t("webShell.route.settings")}
  </h1>

  <!-- Two groups, as on Android (`device-setup` "Settings structure"): who this device is paired
       with, then how this device behaves. While monitoring the connection is read-only. -->
  <section class="gs-stack gs-stack--tight" aria-labelledby="settings-connections-title">
    <h2
      id="settings-connections-title"
      class="gs-group__title"
      data-testid="settings_group_connections"
    >
      {$t("native.ui.connections.title")}
    </h2>
    <div class="gs-group" data-testid="settings_connections">
      {#if $app.paired}
        <div class="gs-stack gs-stack--tight" data-testid="settings_connection_row">
          <span>{name ?? $t(connectionDefaultKey)}</span>
          <span class="gs-hint">
            {$app.role === "parent"
              ? $t("native.ui.role.baby.title")
              : $t("native.ui.role.parent.title")}
          </span>
          {#if $app.monitoring}
            <span class="gs-in-use" data-testid="settings_connection_in_use">
              {$t("native.ui.connections.inUse")}
            </span>
          {/if}
        </div>
        {#if $app.monitoring}
          <p class="gs-hint" data-testid="settings_connections_read_only">
            {$t("native.ui.connections.readOnlyNote")}
          </p>
        {:else}
          <Button
            variant="outline"
            block
            testid="settings_forget"
            onclick={() => (forgetOpen = true)}
          >
            {$app.role === "parent"
              ? $t("native.ui.settings.forgetBaby")
              : $t("native.ui.settings.forgetParent")}
          </Button>
        {/if}
      {:else}
        <p class="gs-muted" data-testid="settings_not_paired">{$t("native.ui.home.empty")}</p>
      {/if}
      <ProjectServerSection />
    </div>
  </section>

  <h2 class="gs-group__title" data-testid="settings_group_phone">
    {$t("native.ui.settings.group.thisPhone")}
  </h2>

  <div class="gs-stack gs-stack--tight">
    <label for="settings-device-name" class="gs-group__title">
      {$t("native.ui.settings.deviceName")}
    </label>
    <input
      id="settings-device-name"
      class="gs-input"
      type="text"
      maxlength="30"
      autocomplete="off"
      aria-describedby="settings-device-name-help"
      data-testid="settings_device_name"
      value={$settings.deviceName}
      oninput={(event) => {
        const deviceName = event.currentTarget.value;
        controller.updateSettings((st) => ({ ...st, deviceName }));
      }}
    />
    <p id="settings-device-name-help" class="gs-hint" data-testid="settings_device_name_help">
      {$t("native.ui.settings.deviceNameHelp")}
    </p>
  </div>

  <!-- The baby device has no Display page: its screen is always the dim kiosk. -->
  {#if $app.role !== "baby"}
    <fieldset class="gs-group" data-testid="settings_theme">
      <legend>{$t("native.ui.settings.group.display")}</legend>
      {#each THEMES as theme (theme.value)}
        <label class="gs-choice">
          <input
            type="radio"
            name="theme"
            value={theme.value}
            checked={$settings.theme === theme.value}
            data-testid={`settings_theme_${theme.value}`}
            onchange={() => chooseTheme(theme.value)}
          />
          <span>{$t(theme.label)}</span>
        </label>
      {/each}
    </fieldset>

    <fieldset class="gs-group" data-testid="settings_group_night">
      <legend>{$t("native.ui.settings.night.group")}</legend>
      <p class="gs-night-title">{$t("native.ui.settings.night.title")}</p>
      <p class="gs-muted">{$t("native.ui.settings.night.hint")}</p>
      {#each NIGHT_MODE_CHOICES as mode (mode.value)}
        <label class="gs-choice">
          <input
            type="radio"
            name="night"
            value={mode.value}
            checked={$settings.nightMode === mode.value}
            data-testid={`settings_night_${mode.value}`}
            onchange={() => chooseNightMode(mode.value)}
          />
          <span>{$t(mode.label)}</span>
        </label>
      {/each}
      {#if $settings.nightMode === "auto"}
        <div class="gs-night-window" data-testid="settings_night_window">
          <span>{$t("native.ui.settings.night.between")}</span>
          <input
            type="time"
            class="gs-input"
            value={minuteToTimeValue($settings.nightFromMinute)}
            aria-label={$t("native.ui.settings.night.fromA11y", {
              time: minuteToTimeValue($settings.nightFromMinute),
            })}
            data-testid="settings_night_from"
            onchange={(event) => chooseNightTime("from", event)}
          />
          <span aria-hidden="true">–</span>
          <input
            type="time"
            class="gs-input"
            value={minuteToTimeValue($settings.nightToMinute)}
            aria-label={$t("native.ui.settings.night.untilA11y", {
              time: minuteToTimeValue($settings.nightToMinute),
            })}
            data-testid="settings_night_to"
            onchange={(event) => chooseNightTime("to", event)}
          />
        </div>
      {/if}
      <p class="gs-muted" data-testid="settings_night_status">{nightStatus}</p>
      <p class="gs-muted" data-testid="settings_night_note">
        {$t("native.ui.settings.night.note")}
      </p>
    </fieldset>
  {/if}

  <div class="gs-group">
    <label for="settings-language" class="gs-group__title">
      {$t("native.ui.settings.group.language")}
    </label>
    <select
      id="settings-language"
      class="gs-select"
      data-testid="settings_language"
      value={$settings.language ?? ""}
      onchange={chooseLanguage}
    >
      <option value="">{$t("native.ui.settings.lang.system")}</option>
      {#each LOCALES as code (code)}
        <option value={code} lang={code} dir="auto">{ENDONYMS[code]}</option>
      {/each}
    </select>
  </div>

  {#if $app.role === "baby"}
    <div class="gs-group" data-testid="settings_sound">
      <span class="gs-group__title">{$t("native.ui.settings.group.soundDetection")}</span>
      <label for="settings-sensitivity">{$t("native.ui.settings.sensitivity")}</label>
      <input
        id="settings-sensitivity"
        class="gs-range"
        type="range"
        min="0"
        max="100"
        step="5"
        value={sensitivityOf($settings.threshold)}
        data-testid="settings_sensitivity"
        onchange={chooseSensitivity}
      />
      <div class="gs-range-labels" aria-hidden="true">
        <span>{$t("native.ui.settings.lessSensitive")}</span>
        <span>{$t("native.ui.settings.moreSensitive")}</span>
      </div>
    </div>
    <div class="gs-group" data-testid="settings_talk_back">
      <span class="gs-group__title">{$t("webScreens.talk.settingsTitle")}</span>
      <Switch
        label={$t("webScreens.talk.settingsToggle")}
        checked={$settings.talkBackEnabled}
        testid="baby_talk_toggle"
        onchange={(enabled) =>
          controller.updateSettings((s) => ({ ...s, talkBackEnabled: enabled }))}
      />
      <label for="settings-talk-volume">
        {$t("webScreens.talk.settingsVolume", { percent: talkPct })}
      </label>
      <input
        id="settings-talk-volume"
        class="gs-range"
        type="range"
        min={TALK_VOLUME_MIN_PCT}
        max={TALK_VOLUME_MAX_PCT}
        step={TALK_VOLUME_STEP_PCT}
        value={talkPct}
        data-testid="baby_talk_volume"
        disabled={!$settings.talkBackEnabled}
        onchange={chooseTalkLevel}
      />
      <Switch
        label={$t("webScreens.talk.settingsChime")}
        checked={$settings.talkChime}
        disabled={!$settings.talkBackEnabled}
        testid="baby_talk_chime_toggle"
        onchange={(chime) => controller.updateSettings((s) => ({ ...s, talkChime: chime }))}
      />
      <Button
        variant="outline"
        testid="baby_talk_play_chime"
        disabled={!$settings.talkBackEnabled}
        onclick={() => controller.playTalkChimeSample()}
      >
        {$t("webScreens.talk.settingsPlayChime")}
      </Button>
    </div>
  {:else if $app.role === "parent"}
    <p class="gs-muted" data-testid="settings_sensitivity_note">
      {$t("webScreens.settings.sensitivityBabyOnly")}
    </p>
    <div class="gs-group" data-testid="settings_alerts">
      <span class="gs-group__title">{$t("native.ui.settings.group.alerts")}</span>
      <DefaultAlertSettingPicker />
      <a
        class="gs-link-row"
        href="/settings/alarm-tone"
        use:link={router}
        data-testid="settings_alarm_tone"
      >
        <span>{$t("native.ui.settings.alarmTone.label")}</span>
        <span class="gs-hint" data-testid="settings_alarm_tone_name">
          {$t(
            (
              ALARM_TONE_COPY[$settings.connectionAlarmTone as AlarmToneId] ??
              ALARM_TONE_COPY.classic
            ).name,
          )}
        </span>
      </a>
      <SoftAlertSetting />
      <AdaptVolumeSetting />
    </div>
  {:else}
    <!-- Before a role is chosen the parent's default alert setting can already be picked. -->
    <div class="gs-group" data-testid="settings_alerts">
      <span class="gs-group__title">{$t("native.ui.settings.group.alerts")}</span>
      <DefaultAlertSettingPicker />
    </div>
  {/if}

  <div class="gs-group" data-testid="settings_about">
    <span class="gs-group__title">{$t("native.ui.settings.group.about")}</span>
    <p class="gs-muted" data-testid="settings_font_credit">
      {$t("native.ui.settings.fontCredit")}
    </p>
  </div>

  <div class="gs-group" data-testid="settings_advanced">
    {#key switchKey}
      <Switch
        label={$t("native.ui.settings.advanced.toggle")}
        checked={$settings.advancedEnabled}
        testid="settings_advanced_toggle"
        onchange={toggleAdvanced}
      />
    {/key}
    {#if $settings.advancedEnabled}
      <OnlyLocalSetting />
      {#if controller.localMode && $lanAddress}
        <div class="gs-stack gs-stack--tight">
          <span class="gs-group__title">{$t("webScreens.settings.lanAddressLabel")}</span>
          <span data-testid="advanced_lan_address">{$lanAddress}</span>
          <p class="gs-hint">{$t("webScreens.settings.lanAddressHint")}</p>
        </div>
      {/if}
      <div class="gs-stack gs-stack--tight">
        <span class="gs-group__title">{$t("native.ui.settings.urlsLabel")}</span>
        <ul class="gs-stack gs-stack--tight" role="list" data-testid="settings_url_list">
          {#each $settings.signalingUrls as url, i (url)}
            <li class="gs-url-row">
              <span>{url}</span>
              <Button
                variant="text"
                testid={`settings_url_remove_${i}`}
                onclick={() => removeUrl(url)}
              >
                {$t("native.ui.common.remove")}
              </Button>
            </li>
          {/each}
        </ul>
        <form class="gs-stack gs-stack--tight" onsubmit={addUrl}>
          <label for="settings-url" class="gs-hint">{$t("native.ui.settings.url.new")}</label>
          <input
            id="settings-url"
            class="gs-input"
            type="text"
            inputmode="url"
            spellcheck="false"
            autocomplete="off"
            autocapitalize="off"
            data-testid="settings_url_input"
            bind:value={newUrl}
            oninput={() => (urlInvalid = false)}
          />
          {#if urlInvalid}
            <Banner
              tone="bad"
              message={$t("native.ui.settings.url.invalid")}
              testid="settings_url_error"
            />
          {/if}
          <Button type="submit" variant="tonal" testid="settings_url_add">
            {$t("native.ui.common.add")}
          </Button>
        </form>
        <p class="gs-hint">{$t("webScreens.settings.urlHint")}</p>
        <!-- autocomplete="off" on user name and password: the browser password manager must not
             store TURN credentials; the web client keeps them in memory only (guardrail 7.2). -->
        <form class="gs-stack gs-stack--tight" onsubmit={saveTurn} data-testid="settings_turn_form">
          <label for="settings-turn" class="gs-group__title">
            {$t("native.ui.settings.turn.label")}
          </label>
          <input
            id="settings-turn"
            class="gs-input"
            type="text"
            inputmode="url"
            spellcheck="false"
            autocomplete="off"
            autocapitalize="off"
            data-testid="settings_turn"
            bind:value={turnUrl}
            oninput={() => (turnError = null)}
          />
          <label for="settings-turn-user" class="gs-hint">
            {$t("native.ui.settings.turn.username")}
          </label>
          <input
            id="settings-turn-user"
            class="gs-input"
            type="text"
            spellcheck="false"
            autocomplete="off"
            autocapitalize="off"
            data-testid="settings_turn_user"
            bind:value={turnUser}
            oninput={() => (turnError = null)}
          />
          <label for="settings-turn-pass" class="gs-hint">
            {$t("native.ui.settings.turn.password")}
          </label>
          <input
            id="settings-turn-pass"
            class="gs-input"
            type="password"
            autocomplete="off"
            aria-describedby={$settings.turnPasswordSaved ? "settings-turn-pass-saved" : undefined}
            data-testid="settings_turn_pass"
            bind:value={turnPass}
            oninput={() => (turnError = null)}
          />
          {#if $settings.turnPasswordSaved}
            <p id="settings-turn-pass-saved" class="gs-hint" data-testid="settings_turn_pass_saved">
              {$t("native.ui.settings.turn.passwordSaved")}
            </p>
          {/if}
          {#if turnError !== null}
            <Banner
              tone="bad"
              message={turnError === "invalid_address"
                ? $t("native.ui.settings.turn.invalid")
                : $t("native.ui.settings.turn.credentialsInvalid")}
              testid="settings_turn_error"
            />
          {/if}
          <Button type="submit" variant="tonal" testid="settings_turn_save">
            {$t("native.ui.common.save")}
          </Button>
          {#if $settings.turnUrl !== null}
            <Button variant="text" testid="settings_turn_remove" onclick={removeTurn}>
              {$t("native.ui.common.remove")}
            </Button>
          {/if}
        </form>
      </div>
    {/if}
  </div>
</div>

<Dialog
  bind:open={confirmAdvanced}
  title={$t("native.ui.settings.advanced.warning.title")}
  testid="dialog_advanced"
  onclose={() => switchKey++}
>
  <p>{$t("native.ui.settings.advanced.warning.body")}</p>
  {#snippet actions()}
    <Button variant="text" testid="dialog_advanced_cancel" onclick={declineAdvanced}>
      {$t("native.ui.settings.advanced.cancel")}
    </Button>
    <Button testid="dialog_advanced_confirm" onclick={showAdvanced}>
      {$t("native.ui.settings.advanced.confirm")}
    </Button>
  {/snippet}
</Dialog>

<Dialog bind:open={forgetOpen} title={forgetTitle} testid="dialog_forget">
  <p>{$t("native.ui.forget.body")}</p>
  {#snippet actions()}
    <Button variant="text" testid="dialog_forget_cancel" onclick={() => (forgetOpen = false)}>
      {$t("native.ui.common.cancel")}
    </Button>
    <Button variant="danger" testid="dialog_forget_confirm" onclick={forget}>
      {$t("native.ui.forget.confirm")}
    </Button>
  {/snippet}
</Dialog>
