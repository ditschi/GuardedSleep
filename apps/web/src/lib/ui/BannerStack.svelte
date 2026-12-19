<script lang="ts">
  import { useController } from "../contract";
  import type { PauseUi, ReadinessIssue } from "../contract";
  import { locale, t } from "../i18n/store";
  import { READINESS_WORDS, SILENCE_TITLE, UNIT_WARNING_KEYS } from "./banner-copy";
  import {
    bannerLevel,
    browserBanners,
    parentBanners,
    rankBanners,
    type Banner,
    type BannerKind,
  } from "./banners";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import { formatClock, formatDuration } from "./format";
  import { keepOpenDismissed } from "./browser-notes";
  import Glyph from "./Glyph.svelte";
  import { pauseBannerLine } from "./alert-setting-view";
  import { canRequestSilence } from "./parent-view";
  import { everySecond } from "./ticker";

  /**
   * The notices on the parent monitor (`parent-alerts` "Banner priority on the monitor"): at most
   * two cards, ranked, and one "+N more" row that opens the rest. Each card takes its colour from
   * the fixed `--safety-*` tokens by level, so night mode cannot recolour it. A new warn or alert
   * card is announced once through its live region (it appears with the card and stays quiet
   * while the card stays). The browser has no readiness checker, so a "Fix" exists only where this
   * page can act.
   */
  type Props = {
    /** "Fix" on the "no recent test alert" item opens the test sheet. */
    ontest: () => void;
  };

  let { ontest }: Props = $props();

  /** The pause banner's duration choices (`parent-alerts` "Banner changes the duration"). */
  const PAUSE_DURATIONS: readonly number[] = [5, 10, 30];

  const controller = useController();
  const { parent, pageGuard } = controller;

  // The plain "keep this page open" note can be put away for this page's life (see
  // `keepOpenDismissed`): it would otherwise hold one of the two places all night. Its warning
  // variants (wake lock lost) cannot.
  const ranked = $derived(
    rankBanners([
      ...parentBanners($parent, $everySecond.wallMs),
      ...browserBanners($pageGuard).filter(
        (b) => !(b.id === "browser_keep_open" && $keepOpenDismissed),
      ),
    ]),
  );
  let listOpen = $state(false);
  $effect(() => {
    if (ranked.folded.length === 0) listOpen = false;
  });

  interface Words {
    title: string;
    body: string | null;
  }

  function wordsOf(b: Banner): Words | null {
    const p = $parent;
    const kind: BannerKind = b.kind;
    switch (kind) {
      case "security":
        return {
          title: $t("native.ui.parent.securityTitle"),
          body: $t("native.ui.parent.securityBody"),
        };
      case "mic_silent":
        return b.id === "mic_permission_lost"
          ? { title: $t("native.ui.parent.unitWarning.micPermissionLost"), body: null }
          : {
              title: $t("native.ui.banner.micSilentTitle"),
              body: $t("native.ui.banner.micSilentBody"),
            };
      case "readiness": {
        const w = READINESS_WORDS[b.id as ReadinessIssue];
        return { title: $t(w.title), body: w.body ? $t(w.body) : null };
      }
      case "baby_battery_low":
        return {
          title: $t("native.ui.battery.babyLow", { percent: p.peer.batteryPct ?? 0 }),
          body: null,
        };
      case "silence":
        return {
          title: $t(SILENCE_TITLE[p.peer.silence] ?? "native.ui.silence.mayRing"),
          // The failed request is said where the user pressed "Fix".
          body: p.silenceRequest === "failed" ? $t("native.ui.silence.failed") : null,
        };
      case "unit_warning": {
        const key = UNIT_WARNING_KEYS[b.id.slice("unit_warning_".length)];
        return key ? { title: $t(key), body: null } : null;
      }
      case "weak_connection":
        return { title: $t("native.ui.link.weak"), body: null };
      case "paused":
        return p.pause === null
          ? null
          : {
              title: pauseBannerLine(p.pause, formatClock(p.pause.untilWallMs, $locale), $t),
              body: null,
            };
      case "gentle_alerts":
        return {
          title: $t("native.ui.pause.bannerGentle", {
            time: formatClock(p.softWindowUntilWallMs ?? 0, $locale),
          }),
          body: null,
        };
      // The gate's panel covers the monitor; it never has a card.
      case "browser_sound_gate":
        return null;
      case "browser_keep_open":
        if (b.id.endsWith("lost"))
          return { title: $t("webScreens.guard.wakeLockLost"), body: null };
        if (b.id.endsWith("unsupported")) {
          return { title: $t("webScreens.guard.wakeLockUnsupported"), body: null };
        }
        return {
          title: $t("webScreens.parent.keepOpenTitle"),
          body: $t("webScreens.parent.keepOpenBody"),
        };
      case "browser_away": {
        const away = $pageGuard.away;
        if (away === null) return null;
        return {
          title: $t(
            away.kind === "sleep"
              ? "webScreens.guard.awaySleep"
              : "webScreens.guard.awayBackground",
            { duration: formatDuration($t, away.awayMs) },
          ),
          body: null,
        };
      }
    }
  }

  interface Action {
    label: string;
    run: () => void;
    disabled?: boolean;
  }

  function actionOf(b: Banner): Action | null {
    const p = $parent;
    switch (b.kind) {
      case "readiness":
        return b.id === "never_tested" ? { label: $t("native.ui.banner.fix"), run: ontest } : null;
      case "silence":
        return canRequestSilence(p)
          ? {
              label:
                p.silenceRequest === "pending"
                  ? $t("native.ui.silence.pending")
                  : $t("native.ui.banner.fix"),
              run: () => controller.requestSilenceBaby(),
              disabled: p.silenceRequest === "pending",
            }
          : null;
      case "browser_keep_open":
        if (b.id.endsWith("lost")) {
          return {
            label: $t("webScreens.guard.wakeLockRetry"),
            run: () => controller.retryKeepAwake(),
          };
        }
        return b.id === "browser_keep_open"
          ? { label: $t("native.ui.common.ok"), run: () => keepOpenDismissed.set(true) }
          : null;
      case "browser_away":
        return { label: $t("native.ui.common.ok"), run: () => controller.dismissAwayReport() };
      default:
        return null;
    }
  }

  const foldedTitles = $derived(
    ranked.folded.map((b) => wordsOf(b)?.title).filter((x): x is string => x !== undefined),
  );
</script>

<!-- The duration choices and End of a running pause; the core decides everything else. -->
{#snippet pauseControls(pause: PauseUi)}
  <p class="gs-notice__body" data-testid="pause_noise_indicator">
    {$t(
      pause.noiseSeen
        ? "native.ui.pause.noiseIndicatorNoise"
        : "native.ui.pause.noiseIndicatorQuiet",
    )}
  </p>
  <div class="gs-notice__actions">
    {#each PAUSE_DURATIONS as minutes (minutes)}
      <Button
        variant="outline"
        testid={`pause_duration_${minutes}`}
        onclick={() => controller.changePause(minutes)}
      >
        {$t("native.ui.pause.minutes", { minutes })}
        <span class="gs-button__sub">
          {$t("native.ui.pause.consequenceUntil", {
            time: formatClock($everySecond.wallMs + minutes * 60_000, $locale),
          })}
        </span>
      </Button>
    {/each}
    <Button variant="outline" testid="pause_end_button" onclick={() => controller.endPause()}>
      {$t("native.ui.pause.end")}
      <span class="gs-button__sub">{$t("native.ui.pause.consequenceEnd")}</span>
    </Button>
  </div>
{/snippet}

{#snippet card(b: Banner, live: boolean)}
  {@const words = wordsOf(b)}
  {@const action = actionOf(b)}
  {@const level = bannerLevel(b.kind, b.id)}
  {#if words}
    <div
      class="gs-notice"
      data-level={level}
      data-kind={b.kind}
      data-state={b.kind === "browser_keep_open"
        ? b.id.slice("browser_keep_open".length + 1) || undefined
        : undefined}
      data-away={b.kind === "browser_away" ? $pageGuard.away?.kind : undefined}
      data-testid={b.kind === "paused"
        ? "pause_banner"
        : b.kind === "gentle_alerts"
          ? "gentle_alerts_banner"
          : b.kind === "weak_connection"
            ? "link_weak_chip"
            : `parent_banner_${b.id}`}
      role={!live
        ? undefined
        : level === "alert"
          ? "alert"
          : level === "warn"
            ? "status"
            : undefined}
    >
      <Glyph name={level === "alert" || level === "warn" ? "alert" : "info"} />
      <div class="gs-notice__text">
        <p class="gs-notice__title">{words.title}</p>
        {#if words.body}
          <p
            class="gs-notice__body"
            data-testid={b.kind === "silence" ? "sheet_silence_failed" : undefined}
          >
            {words.body}
          </p>
        {/if}
        {#if b.kind === "paused" && $parent.pause !== null}
          {@render pauseControls($parent.pause)}
        {/if}
      </div>
      {#if action}
        <Button
          variant="outline"
          disabled={action.disabled}
          testid={`parent_banner_${b.id}_action`}
          onclick={action.run}
        >
          {action.label}
        </Button>
      {/if}
    </div>
  {/if}
{/snippet}

{#if ranked.shown.length > 0}
  <div class="gs-notices" data-testid="parent_banners">
    {#each ranked.shown as b (b.id)}
      {@render card(b, true)}
    {/each}
    {#if ranked.folded.length > 0}
      <button
        type="button"
        class="gs-notices__more"
        data-testid="parent_banner_more"
        onclick={() => (listOpen = true)}
      >
        {$t("native.ui.banner.more", { count: ranked.folded.length })}
        <!-- The accessible name starts with the visible words (WCAG 2.5.3) and then lists them. -->
        <span class="gs-sr-only">: {foldedTitles.join(", ")}</span>
      </button>
    {/if}
  </div>
{/if}

<Dialog status bind:open={listOpen} title={$t("native.ui.banner.listTitle")} testid="sheet_banners">
  {#if listOpen}
    <div class="gs-notices">
      {#each ranked.folded as b (b.id)}
        {@render card(b, false)}
      {/each}
    </div>
  {/if}
  {#snippet actions()}
    <Button variant="text" onclick={() => (listOpen = false)}>{$t("native.ui.common.ok")}</Button>
  {/snippet}
</Dialog>
