<script lang="ts">
  import { t } from "../i18n/store";

  // The sensitivity slider with its label and end captions; one look for the baby's own settings
  // and the parent's Sensitivity control. Position 0..100 maps to the threshold in `sensitivity.ts`.
  let {
    id,
    testid,
    position,
    onchoose,
  }: { id: string; testid: string; position: number; onchoose: (position: number) => void } =
    $props();
</script>

<label for={id}>{$t("native.ui.settings.sensitivity")}</label>
<input
  {id}
  class="gs-range"
  type="range"
  min="0"
  max="100"
  step="5"
  value={position}
  data-testid={testid}
  onchange={(e) => onchoose(Number(e.currentTarget.value))}
/>
<div class="gs-range-labels" aria-hidden="true">
  <span>{$t("native.ui.settings.lessSensitive")}</span>
  <span>{$t("native.ui.settings.moreSensitive")}</span>
</div>
