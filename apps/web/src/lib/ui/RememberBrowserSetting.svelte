<script lang="ts">
  import type { RememberBrowser } from "../contract";
  import { t } from "../i18n/store";
  import Switch from "./Switch.svelte";

  // The switch reads only contract state; turning it on or off arrives with the restore slice.
  const { state }: { state: RememberBrowser } = $props();
</script>

<div class="gs-stack gs-stack--tight">
  <Switch
    label={$t("webScreens.settings.rememberBrowser.label")}
    checked={state === "on"}
    disabled={state === "unavailable" || state === "other_tab"}
    testid="settings_remember_browser"
  />
  <p class="gs-hint" data-testid="settings_remember_browser_disclosure">
    {$t("webScreens.settings.rememberBrowser.disclosure")}
  </p>
  <p class="gs-hint">{$t("webScreens.settings.rememberBrowser.mayDelete")}</p>
  {#if state === "unavailable"}
    <p class="gs-hint" data-testid="settings_remember_browser_unavailable">
      {$t("webScreens.settings.rememberBrowser.unavailable")}
    </p>
  {:else if state === "other_tab"}
    <p class="gs-hint" data-testid="settings_remember_browser_other_tab">
      {$t("webScreens.settings.rememberBrowser.otherTab")}
    </p>
  {/if}
</div>
