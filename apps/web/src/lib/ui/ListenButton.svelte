<script lang="ts">
  import { t } from "../i18n/store";
  import Glyph from "./Glyph.svelte";

  /**
   * One tap starts the one Listen (`one-quiet-rule` D3); while it runs `ListenLine` takes this
   * place. No hold, slide or lock gesture, and no time of its own: the core ends the Listen.
   */
  type Props = {
    /** Listening needs a connected link. */
    enabled: boolean;
    onstart: () => void;
    testid?: string;
    /** `alert` is the compact row on the noise alert screen. */
    variant?: "primary" | "alert";
  };

  let { enabled, onstart, testid, variant = "primary" }: Props = $props();

  const stateId = $props.id();
</script>

<button
  type="button"
  class="gs-listen"
  data-variant={variant}
  data-listen="off"
  data-testid={testid}
  disabled={!enabled}
  aria-describedby={stateId}
  onclick={onstart}
>
  <span class="gs-listen__icon"><Glyph name="headphones" /></span>
  <span class="gs-listen__text">
    <span class="gs-listen__title">
      {enabled ? $t("native.ui.listen.idle") : $t("native.ui.listen.disabled")}
    </span>
    <span class="gs-listen__sub">
      {enabled ? $t("native.ui.listen.idleSub") : $t("native.ui.listen.disabledSub")}
    </span>
  </span>
</button>
<!-- The state in words for assistive technology. -->
<span id={stateId} class="gs-sr-only">{$t("native.ui.listen.stateOff")}</span>
