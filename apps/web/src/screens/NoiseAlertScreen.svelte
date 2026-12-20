<script lang="ts">
  import { useController } from "../lib/contract";
  import { locale, t } from "../lib/i18n/store";
  import AlertTemplate from "../lib/ui/AlertTemplate.svelte";
  import Button from "../lib/ui/Button.svelte";
  import { formatClock, formatElapsed, levelWordKey, spokenDuration } from "../lib/ui/format";
  import Glyph from "../lib/ui/Glyph.svelte";
  import ListenButton from "../lib/ui/ListenButton.svelte";
  import ListenLine from "../lib/ui/ListenLine.svelte";
  import Meter from "../lib/ui/Meter.svelte";
  import { connectionName, statusHeadline, statusKindOf } from "../lib/ui/parent-view";
  import { everySecond } from "../lib/ui/ticker";
  import { durationOf } from "../lib/time";

  /**
   * S10: a noise alert in the page on the shared template with the wine palette (frames 08 and 31),
   * over everything else but a lost connection. While it runs the quiet row holds Listen and the
   * pause; once it ended, OK closes it. Quiet has no Undo.
   */
  let { onclose }: { onclose: () => void } = $props();

  const controller = useController();
  const { app, parent } = controller;

  const ended = $derived(!$parent.noiseAlertActive);
  const since = $derived($parent.noiseSinceWallMs);
  const sinceClock = $derived(since === null ? "" : formatClock(since, $locale));
  const ageMs = $derived(durationOf(since === null ? 0 : Math.max(0, $everySecond.wallMs - since)));
  const counter = $derived({
    text: formatElapsed(ageMs),
    label: $t("native.ui.noiseAlert.counterLabel", { time: sinceClock }),
    spoken: $t("native.ui.noiseAlert.counterA11y", {
      duration: spokenDuration($t, ageMs),
      time: sinceClock,
    }),
  });
  const soundOn = $derived($parent.alertSetting?.sound.on ?? true);
  /** The same notion Listen uses: no audio can play without a connected link. */
  const connected = $derived($parent.link.phase === "connected");
  const playing = $derived(soundOn && connected);
  const stripText = $derived(
    statusHeadline($t, statusKindOf($parent.link), $parent.link, connectionName($app.peerName)),
  );

  const elsewhere = $derived($parent.claimedElsewhere);
  const claimResult = $derived($parent.claimResult);

  /** One tap starts Quiet for the core's default time; the banner then extends or ends it. */
  function pause(): void {
    controller.startPause();
    onclose();
  }
</script>

<AlertTemplate
  palette="noise"
  label={$t(
    ended
      ? "native.ui.noiseAlert.labelStopped"
      : playing
        ? "native.ui.noiseAlert.labelSound"
        : soundOn
          ? "native.ui.noiseAlert.labelNoSound"
          : "native.ui.noiseAlert.labelVibrate",
  )}
  headline={$t("native.ui.alert.title")}
  headlineId="alert-title"
  headlineTestid="alert_title"
  testid="parent_noise_alert"
  counter={since === null ? undefined : counter}
  counterTestid="alert_since"
  sentence={ended
    ? $t("native.ui.alert.ended")
    : playing
      ? $t("native.ui.noiseAlert.sentenceSound")
      : undefined}
  sentenceTestid="alert_sentence"
>
  {#snippet strip()}
    <Glyph name="alert" />
    <span data-testid="alert_connection_bar">{stripText}</span>
  {/snippet}
  {#snippet body()}
    <div class="gs-alert__panel">
      <Meter
        level={$parent.level}
        threshold={$parent.babyThreshold}
        label={$t("native.ui.parent.meterA11y", { level: $t(levelWordKey($parent.level)) })}
        testid="alert_meter"
      />
    </div>
  {/snippet}
  {#snippet quiet()}
    {#if !ended}
      {#if elsewhere !== null}
        <p class="gs-alert__sentence" data-testid="claim_elsewhere">
          {$t("native.ui.noiseAlert.otherGoingToBaby", {
            name: elsewhere.name ?? $t("native.ui.noiseAlert.otherParentDefaultName"),
            time: formatClock(elsewhere.sinceWallMs, $locale),
          })}
        </p>
      {/if}
      {#if claimResult !== null}
        <p class="gs-alert__sentence" data-testid="claim_result">
          {$t(
            claimResult === "delivered"
              ? "native.ui.noiseAlert.claimDelivered"
              : "native.ui.noiseAlert.claimNotDelivered",
          )}
        </p>
      {/if}
      {#if $parent.claimOffered}
        <Button
          variant="alert-outline"
          block
          testid="claim_action"
          onclick={() => controller.claimNoise()}
        >
          {$t("native.ui.noiseAlert.claimAction")}
        </Button>
      {/if}
      <div class="gs-alert__row">
        {#if $parent.listen === "on" && $parent.listenUntilElapsedMs !== null}
          <ListenLine
            variant="alert"
            untilElapsedMs={$parent.listenUntilElapsedMs}
            nowMs={$everySecond.elapsedMs}
            onextend={() => controller.extendListen()}
            onstop={() => controller.setListen("off")}
          />
        {:else}
          <ListenButton
            variant="alert"
            enabled={connected}
            onstart={() => controller.setListen("on")}
            testid="alert_listen"
          />
        {/if}
        <Button variant="alert-outline" testid="alert_pause_button" onclick={pause}>
          {$t("native.ui.pause.chip")}
        </Button>
      </div>
    {/if}
  {/snippet}
  {#snippet action()}
    {#if ended}
      <Button block testid="alert_close" onclick={onclose}>{$t("native.ui.common.ok")}</Button>
    {/if}
  {/snippet}
</AlertTemplate>
