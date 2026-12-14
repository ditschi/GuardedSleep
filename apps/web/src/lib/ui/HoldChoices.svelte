<script lang="ts">
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";

  // The hold choices as a labelled button row; buttons carry `<testidPrefix>_<seconds>`.
  let {
    id,
    testidPrefix,
    choices,
    selected,
    onchoose,
  }: {
    id: string;
    testidPrefix: string;
    choices: readonly number[];
    selected: number | null;
    onchoose: (seconds: number) => void;
  } = $props();
</script>

<span id={`${id}-label`}>{$t("native.ui.settings.holdLabel")}</span>
<div class="gs-choice-row" role="group" aria-labelledby={`${id}-label`}>
  {#each choices as seconds (seconds)}
    <Button
      variant="outline"
      testid={`${testidPrefix}_${seconds}`}
      pressed={selected === seconds}
      onclick={() => onchoose(seconds)}
    >
      {$t("native.ui.common.secondsShort", { seconds })}
    </Button>
  {/each}
</div>
