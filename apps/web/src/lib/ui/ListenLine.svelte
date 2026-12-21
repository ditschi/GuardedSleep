<script lang="ts">
  import type { ElapsedMs } from "../time";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";

  /**
   * The running Listen: "Listening, N s" with "+1 min" and "Stop". The seconds are read off the
   * core's end time (`listen_until`); nothing here counts time or ends the Listen.
   */
  type Props = {
    untilElapsedMs: ElapsedMs;
    nowMs: ElapsedMs;
    onextend: () => void;
    onstop: () => void;
    /** `alert` is the compact row on the noise alert screen. */
    variant?: "primary" | "alert";
  };

  let { untilElapsedMs, nowMs, onextend, onstop, variant = "primary" }: Props = $props();

  const seconds = $derived(Math.max(0, Math.ceil((untilElapsedMs - nowMs) / 1000)));
</script>

<div class="gs-listen-line" data-variant={variant} data-testid="listen_line">
  <!-- Visual only: a live region would read the countdown out every second. -->
  <span class="gs-listen-line__text">{$t("native.ui.listen.line", { seconds })}</span>
  <Button
    variant={variant === "alert" ? "alert-outline" : "tonal"}
    testid="listen_extend_button"
    onclick={onextend}
  >
    {$t("native.ui.listen.extend")}
  </Button>
  <Button
    variant={variant === "alert" ? "alert-outline" : "tonal"}
    testid="listen_stop_button"
    onclick={onstop}
  >
    {$t("native.ui.listen.stop")}
  </Button>
</div>
