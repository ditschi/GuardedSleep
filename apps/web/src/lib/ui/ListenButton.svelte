<script lang="ts">
  import { t } from "../i18n/store";
  import Glyph from "./Glyph.svelte";

  /**
   * One tap starts the one Listen (`one-quiet-rule` D3); while it runs `ListenLine` shows its time.
   * On the monitor the button keeps its place and then stops it (`on`). No hold, slide or lock gesture, and no time of its own: the core ends the Listen.
   */
  type Props = {
    /** Listening needs a connected link. */
    enabled: boolean;
    onstart: () => void;
    testid?: string;
    /** `alert` is the compact row on the noise alert screen, `dock` half of the monitor's row. */
    variant?: "primary" | "alert" | "dock";
    /** A Listen is running: a tap calls `onstop`. */
    on?: boolean;
    onstop?: () => void;
  };

  let { enabled, onstart, testid, variant = "primary", on = false, onstop }: Props = $props();

  const stateId = $props.id();
</script>

<button
  type="button"
  class="gs-listen"
  data-variant={variant}
  data-listen={on ? "on" : "off"}
  data-testid={testid}
  disabled={!enabled}
  aria-describedby={stateId}
  onclick={() => (on ? onstop?.() : onstart())}
>
  <span class="gs-listen__icon"><Glyph name={on ? "stop" : "headphones"} /></span>
  <span class="gs-listen__text">
    <span class="gs-listen__title">
      {#if on}
        {$t("native.ui.listen.on")}
      {:else}
        {enabled ? $t("native.ui.listen.idle") : $t("native.ui.listen.disabled")}
      {/if}
    </span>
    <span class="gs-listen__sub">
      {#if on}
        {$t("native.ui.listen.onSub")}
      {:else}
        {enabled ? $t("native.ui.listen.idleSub") : $t("native.ui.listen.disabledSub")}
      {/if}
    </span>
  </span>
</button>
<!-- The state in words for assistive technology. -->
<span id={stateId} class="gs-sr-only"
  >{$t(on ? "native.ui.listen.stateOn" : "native.ui.listen.stateOff")}</span
>
