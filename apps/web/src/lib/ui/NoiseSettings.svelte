<script lang="ts">
  import { NoiseChoices, noiseSettingsView, useController } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";

  // The choices come from the contract (the same lists as Android); the core ignores out-of-range values.
  const controller = useController();
  const { app, settings } = controller;

  const view = $derived(noiseSettingsView($app.role, $settings));
</script>

<div class="gs-stack gs-stack--tight" data-testid="settings_hold">
  <span id="settings-hold-label">{$t("native.ui.settings.holdLabel")}</span>
  <div class="gs-choice-row" role="group" aria-labelledby="settings-hold-label">
    {#each view.holdChoices as seconds (seconds)}
      <Button
        variant="outline"
        testid={`settings_hold_${seconds}`}
        pressed={view.holdSelected === seconds}
        onclick={() => controller.updateSettings((s) => ({ ...s, holdSeconds: seconds }))}
      >
        {$t("native.ui.common.secondsShort", { seconds })}
      </Button>
    {/each}
  </div>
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
