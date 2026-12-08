<script lang="ts">
  import { onMount } from "svelte";
  import { useController } from "../contract";
  import { t } from "../i18n/store";

  const controller = useController();
  const { settings, webTalk } = controller;
  let input: HTMLInputElement | undefined = $state();

  // The switch shows the stored setting, not the click: a refused permission puts it back, even when
  // the setting itself did not change. Every settings update re-runs this.
  $effect(() => {
    const { adaptStartVolume } = $settings;
    if (input) input.checked = adaptStartVolume;
  });

  // Learn the browser's permission state without asking: a revoked grant shows at once.
  onMount(() => {
    void controller.refreshAdaptStartVolume();
  });
</script>

<div class="gs-stack gs-stack--tight" data-testid="settings_adapt_volume">
  <label class="gs-switch">
    <span>{$t("native.ui.adaptVolume.switch")}</span>
    <input
      bind:this={input}
      class="gs-switch__input"
      type="checkbox"
      role="switch"
      data-testid="adapt_volume_switch"
      checked={$settings.adaptStartVolume}
      disabled={$webTalk.micUnsupported}
      onchange={(event) => controller.setAdaptStartVolume(event.currentTarget.checked)}
    />
  </label>
  <p class="gs-hint" data-testid="adapt_volume_explainer">
    {$t("native.ui.adaptVolume.description")}
  </p>
  <p class="gs-hint" data-testid="adapt_volume_disclosure">
    {$t("native.ui.adaptVolume.disclosure")}
  </p>
  {#if controller.localOrigin}
    <p class="gs-hint" data-testid="adapt_volume_local_origin">
      {$t("native.ui.adaptVolume.localOrigin", { origin: controller.localOrigin })}
    </p>
  {/if}
  <p class="gs-hint" data-testid="adapt_volume_revoke_help">
    {$t("native.ui.adaptVolume.revokeHelp")}
  </p>
  {#if $webTalk.adaptMicDenied}
    <p class="gs-hint" role="status" data-testid="adapt_volume_denied_help">
      {$t("native.ui.adaptVolume.deniedHelp")}
    </p>
  {/if}
</div>
