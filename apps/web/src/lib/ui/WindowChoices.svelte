<script lang="ts">
  import type { MessageKey } from "../i18n/keys";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";

  // The window choices of the loud-time rule as a labelled button row plus its hint. Buttons carry
  // `gate_window_<seconds>`; the hint says what it does in plain words (`gate_window_hint`).
  let {
    id,
    label,
    choices,
    selected,
    onchoose,
  }: {
    id: string;
    label: MessageKey;
    choices: readonly number[];
    selected: number | null;
    onchoose: (seconds: number) => void;
  } = $props();
</script>

<div class="gs-stack gs-stack--tight" data-testid="gate_window_row">
  <span id={`${id}-label`}>{$t(label)}</span>
  <div class="gs-choice-row" role="group" aria-labelledby={`${id}-label`}>
    {#each choices as seconds (seconds)}
      <Button
        variant="outline"
        testid={`gate_window_${seconds}`}
        pressed={selected === seconds}
        onclick={() => onchoose(seconds)}
      >
        {$t("native.ui.common.secondsShort", { seconds })}
      </Button>
    {/each}
  </div>
  <p class="gs-hint" data-testid="gate_window_hint">{$t("native.ui.settings.gateWindowHint")}</p>
</div>
