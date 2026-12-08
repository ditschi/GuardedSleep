<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Chip from "./Chip.svelte";
  import { everySecond } from "./ticker";

  /**
   * What the parent sees about the link besides the banner stack: the liveness line, the slow
   * chip and the "no sound" note. Every fact comes from the core (heartbeat age, link rating,
   * the baby's `no_sound`); nothing here rates the link. Colours come from the safety tokens
   * through the chip tone, never from the colour scheme.
   */
  const { parent } = useController();

  const link = $derived($parent.link);
  const seconds = $derived(
    link.phase === "connected" && link.lastAliveElapsedMs !== null
      ? Math.max(0, Math.round(($everySecond.elapsedMs - link.lastAliveElapsedMs) / 1000))
      : null,
  );
  const slowKey = $derived(
    link.slowCause === "mobile_data"
      ? "native.ui.link.slowMobileData"
      : link.slowCause === "relayed"
        ? "native.ui.link.slowRelayed"
        : "native.ui.link.slow",
  );
</script>

{#if seconds !== null}
  <p class="gs-hint" data-testid="link_liveness">{$t("native.ui.link.liveness", { seconds })}</p>
{/if}
{#if link.quality === "slow"}
  <Chip
    tone="warn"
    testid="link_slow_chip"
    label={$t(slowKey, { seconds: link.slowDelaySeconds ?? 0 })}
  />
{/if}
{#if link.phase === "connected" && $parent.peer.noSound}
  <p class="gs-hint" data-testid="link_no_sound">{$t("native.ui.link.noSound")}</p>
{/if}
