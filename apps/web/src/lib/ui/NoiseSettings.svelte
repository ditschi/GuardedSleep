<script lang="ts">
  import { NoiseChoices, noiseSettingsView, useController } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import HoldChoices from "./HoldChoices.svelte";

  // The choices come from the contract (the same lists as Android); the core ignores out-of-range values.
  const controller = useController();
  const { app, settings } = controller;

  const view = $derived(noiseSettingsView($app.role, $settings));
</script>

<div class="gs-stack gs-stack--tight" data-testid="settings_hold">
  <HoldChoices
    id="settings-hold"
    testidPrefix="settings_hold"
    choices={view.holdChoices}
    selected={view.holdSelected}
    onchoose={(seconds) => controller.updateSettings((s) => ({ ...s, holdSeconds: seconds }))}
  />
  {#if view.moreAlertsHint}
    <p class="gs-hint" data-testid="settings_hold_hint">
      {$t("native.ui.settings.holdHintMoreAlerts")}
    </p>
  {/if}
</div>

{#if view.tailChoices}
  <div class="gs-stack gs-stack--tight" data-testid="settings_tail">
    <span id="settings-tail-label">{$t("native.ui.settings.tailLabel")}</span>
    <div class="gs-choice-row" role="group" aria-labelledby="settings-tail-label">
      {#each view.tailChoices as seconds (seconds)}
        <Button
          variant="outline"
          testid={`settings_tail_${seconds}`}
          pressed={view.tailSelected === seconds}
          onclick={() => controller.updateSettings((s) => ({ ...s, audioTailSeconds: seconds }))}
        >
          {seconds === NoiseChoices.shortTailSeconds
            ? $t("native.ui.settings.tailShort", { seconds })
            : $t("native.ui.common.secondsShort", { seconds })}
        </Button>
      {/each}
    </div>
  </div>
{/if}
