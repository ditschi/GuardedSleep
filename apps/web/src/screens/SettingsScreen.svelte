<script lang="ts">
  import AdaptVolumeSetting from "../lib/ui/AdaptVolumeSetting.svelte";
  import { get } from "svelte/store";
  import {
    MAX_NAME_LENGTH,
    noiseSettingsView,
    signalingRows,
    snapTalkVolume,
    TALK_VOLUME_MAX_PCT,
    TALK_VOLUME_MIN_PCT,
    TALK_VOLUME_STEP_PCT,
    useController,
    type Theme,
    type TurnSaveError,
  } from "../lib/contract";
  import { currentBuildInfo, SOURCE_URL } from "../lib/build-info";
  import { ENDONYMS, isLocale, LOCALES } from "../lib/i18n/bundles";
  import type { MessageKey } from "../lib/i18n/keys";
  import { locale, t } from "../lib/i18n/store";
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
  import Glyph from "../lib/ui/Glyph.svelte";
  import type { GlyphName } from "../lib/ui/glyphs";
  import { formatClock } from "../lib/ui/format";
  import {
    NIGHT_MODE_CHOICES,
    minuteToTimeValue,
    timeValueToMinute,
  } from "../lib/ui/night-choices";
  import WindowChoices from "../lib/ui/WindowChoices.svelte";
  import NoiseSettings from "../lib/ui/NoiseSettings.svelte";
  import SensitivitySlider from "../lib/ui/SensitivitySlider.svelte";
  import { isSignalingUrl, sensitivityOf, thresholdOf } from "../lib/ui/sensitivity";
  import ScreenHeader from "../lib/ui/ScreenHeader.svelte";
  import OnlyLocalSetting from "../lib/ui/OnlyLocalSetting.svelte";
  import AlarmToneList from "../lib/ui/AlarmToneList.svelte";
  import ProjectServerSection from "../lib/ui/ProjectServerSection.svelte";
  import RememberBrowserSetting from "../lib/ui/RememberBrowserSetting.svelte";
  import Switch from "../lib/ui/Switch.svelte";
  import { testAlertRequested } from "../lib/ui/test-alert-request";
  import { createTicker } from "../lib/ui/ticker";

  const controller = useController();
  const router = useRouter();
  const { app, settings, lanAddress } = controller;
  // The baby's window row sits on the Advanced page; the parent sets the window on Home.
  const windowView = $derived(noiseSettingsView($app.role, $settings));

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

  // Settings is a list; each row opens one page that opens no further page (depth limit).
  type Page = "alerts" | "display" | "detection" | "talk" | "language" | "about" | "advanced";
  let page = $state<Page | null>(null);

  const rows = $derived<ReadonlyArray<{ id: Page; label: MessageKey; icon: GlyphName }>>([
    ...($app.role === "baby"
      ? ([
          { id: "detection", label: "native.ui.settings.group.soundDetection", icon: "sound" },
          { id: "talk", label: "webScreens.talk.settingsTitle", icon: "mic" },
        ] as const)
      : ([
          { id: "alerts", label: "native.ui.settings.group.alerts", icon: "bell" },
          { id: "display", label: "native.ui.settings.group.display", icon: "moon" },
        ] as const)),
    { id: "language", label: "native.ui.settings.group.language", icon: "globe" },
    { id: "about", label: "native.ui.settings.group.about", icon: "info" },
    { id: "advanced", label: "native.ui.settings.group.advanced", icon: "settings" },
  ]);

  const pageTitle = $derived(rows.find((r) => r.id === page)?.label ?? null);

  function openRow(id: Page): void {
    if (id === "advanced") confirmAdvanced = true;
    else page = id;
  }

  function openTestAlert(): void {
    testAlertRequested.set(true);
    router.navigate("/parent");
  }

  function back(): void {
    if (page !== null) {
      page = null;
      return;
    }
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

  function chooseSensitivity(value: number): void {
    controller.updateSettings((s) => ({ ...s, threshold: thresholdOf(value) }));
  }

  // ---- advanced: signaling addresses -----------------------------------------------------

  // One warning, then the page: no second switch and no stored unlock (`device-setup`
  // "Opening Advanced").
  let confirmAdvanced = $state(false);
  let newUrl = $state("");
  let urlInvalid = $state(false);
  let removing = $state<string | null>(null);

  const rowOf = (url: string) => signalingRows(get(settings)).find((r) => r.url === url);

  function showAdvanced(): void {
    confirmAdvanced = false;
    page = "advanced";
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
    removing = null;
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
</script>

<div class="gs-screen" data-screen="settings">
  <ScreenHeader onback={back} backTestid="settings_back" />

  <h1 tabindex="-1" data-route-heading data-testid="settings_title">
    {$t("webShell.route.settings")}
  </h1>

  {#if page === null}
    <section class="gs-stack gs-stack--tight" data-testid="settings_connection_block">
      <ProjectServerSection />
      {#if $settings.projectServer && !$settings.onlyLocal}
        <p class="gs-hint" data-testid="settings_connection_switch_hint">
          {$t("native.ui.settings.signaling.projectServerHint")}
        </p>
      {/if}
    </section>

    <h2 class="gs-group__title" data-testid="settings_group_phone">
      {$t("native.ui.settings.group.thisPhone")}
    </h2>

    <ul class="gs-stack gs-stack--tight" role="list">
      {#each rows as row (row.id)}
        <li>
          <button
            type="button"
            class="gs-link-row gs-link-row--symbol"
            data-testid={`settings_row_${row.id}`}
            onclick={() => openRow(row.id)}
          >
            <span class="gs-symbol-tile"><Glyph name={row.icon} /></span>
            <span>{$t(row.label)}</span>
          </button>
        </li>
      {/each}
    </ul>

    <div class="gs-stack gs-stack--tight">
      <label
        for="settings-device-name"
        class="gs-group__title gs-symbol-label"
        data-testid="settings_device_name_label"
      >
        <span class="gs-symbol-tile"><Glyph name="edit" /></span>
        {$t("native.ui.settings.deviceName")}
      </label>
      <input
        id="settings-device-name"
        class="gs-input"
        type="text"
        maxlength={MAX_NAME_LENGTH}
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
    <RememberBrowserSetting state={$settings.rememberBrowser} />
  {:else}
    {#if pageTitle !== null}
      <h2 class="gs-group__title" data-testid="settings_page_title">{$t(pageTitle)}</h2>
    {/if}

    {#if page === "display"}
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
    {:else if page === "language"}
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
    {:else if page === "detection"}
      <div class="gs-group" data-testid="settings_sound">
        <span class="gs-group__title">{$t("native.ui.settings.group.soundDetection")}</span>
        <SensitivitySlider
          id="settings-sensitivity"
          testid="settings_sensitivity"
          position={sensitivityOf($settings.threshold)}
          onchoose={chooseSensitivity}
        />
        <NoiseSettings />
      </div>
    {:else if page === "talk"}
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
    {:else if page === "alerts"}
      <div class="gs-group" data-testid="settings_alerts">
        {#if $app.role === "parent"}
          <p class="gs-muted" data-testid="settings_sensitivity_note">
            {$t("webScreens.settings.sensitivityBabyOnly")}
          </p>
        {/if}
        <AlarmToneList />
        <AdaptVolumeSetting />
        {#if $app.role === "parent" && $app.monitoring}
          <Button variant="outline" block testid="settings_test_alert" onclick={openTestAlert}>
            {$t("native.ui.probe.button")}
          </Button>
          <p class="gs-muted" data-testid="settings_last_test">
            {$settings.lastTestWallMs === null
              ? $t("native.ui.settings.neverTested")
              : $t("native.ui.settings.lastTest", {
                  time: formatClock($settings.lastTestWallMs, $locale),
                })}
          </p>
        {/if}
      </div>
    {:else if page === "about"}
      <div class="gs-group" data-testid="settings_about">
        <p class="gs-muted" data-testid="settings_version">
          {$t("native.ui.settings.version", { ...currentBuildInfo() })}
        </p>
        <p class="gs-muted" data-testid="settings_font_credit">
          {$t("native.ui.settings.fontCredit")}
        </p>
        <p>
          <a
            href={SOURCE_URL}
            target="_blank"
            rel="noopener noreferrer"
            data-testid="settings_source_link"
          >
            {$t("native.ui.settings.sourceCode")}
          </a>
        </p>
      </div>
    {:else if page === "advanced"}
      <div class="gs-group" data-testid="settings_advanced">
        <OnlyLocalSetting />
        {#if windowView.windowChoices}
          <WindowChoices
            id="settings-window"
            label="native.ui.settings.gateWindowLabel"
            choices={windowView.windowChoices}
            selected={windowView.windowSelected}
            onchoose={(seconds) =>
              controller.updateSettings((s) => ({ ...s, windowSeconds: seconds }))}
          />
        {/if}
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
            {#each signalingRows($settings) as row, i (row.url)}
              <li class="gs-url-row" data-testid={`signaling_row_${i}`}>
                <span>
                  {row.isProjectServer ? $t("native.ui.settings.signaling.projectTitle") : row.host}
                </span>
                {#if row.isProjectServer}
                  <span class="gs-hint" data-testid="signaling_project_host">{row.host}</span>
                  <span class="gs-tone-tag" data-testid="signaling_default_chip">
                    {$t("native.ui.settings.signaling.defaultChip")}
                  </span>
                  <p class="gs-hint" data-testid="signaling_project_hint">
                    {$t("native.ui.settings.signaling.projectServerHint")}
                  </p>
                {:else}
                  <Button
                    variant="text"
                    testid={`signaling_delete_${i}`}
                    label={$t("native.ui.settings.signaling.remove", { server: row.host })}
                    onclick={() => (removing = row.url)}
                  >
                    {$t("native.ui.common.remove")}
                  </Button>
                {/if}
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
          <form
            class="gs-stack gs-stack--tight"
            onsubmit={saveTurn}
            data-testid="settings_turn_form"
          >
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
              aria-describedby={$settings.turnPasswordSaved
                ? "settings-turn-pass-saved"
                : undefined}
              data-testid="settings_turn_pass"
              bind:value={turnPass}
              oninput={() => (turnError = null)}
            />
            {#if $settings.turnPasswordSaved}
              <p
                id="settings-turn-pass-saved"
                class="gs-hint"
                data-testid="settings_turn_pass_saved"
              >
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
      </div>
    {/if}
  {/if}
</div>

<Dialog
  bind:open={confirmAdvanced}
  title={$t("native.ui.settings.advanced.warning.title")}
  testid="dialog_advanced"
>
  <p>{$t("native.ui.settings.advanced.warning.body")}</p>
  {#snippet actions()}
    <Button
      variant="text"
      testid="advanced_warning_cancel"
      onclick={() => (confirmAdvanced = false)}
    >
      {$t("native.ui.settings.advanced.cancel")}
    </Button>
    <Button testid="advanced_warning_continue" onclick={showAdvanced}>
      {$t("native.ui.settings.advanced.confirm")}
    </Button>
  {/snippet}
</Dialog>

<Dialog
  open={removing !== null}
  title={$t("native.ui.settings.signaling.remove", {
    server: removing === null ? "" : (rowOf(removing)?.host ?? ""),
  })}
  testid="dialog_signaling_remove"
  onclose={() => (removing = null)}
>
  <p>{$t("native.ui.settings.signaling.removeBody")}</p>
  {#snippet actions()}
    <Button
      variant="text"
      testid="dialog_signaling_remove_cancel"
      onclick={() => (removing = null)}
    >
      {$t("native.ui.forget.keep")}
    </Button>
    <Button
      testid="dialog_signaling_remove_confirm"
      onclick={() => removing !== null && removeUrl(removing)}
    >
      {$t("native.ui.common.remove")}
    </Button>
  {/snippet}
</Dialog>
