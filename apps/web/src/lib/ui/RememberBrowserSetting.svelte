<script lang="ts">
  import { useController, type RememberBrowser } from "../contract";
  import { t } from "../i18n/store";
  import Switch from "./Switch.svelte";

  const controller = useController();
  const { state }: { state: RememberBrowser } = $props();
</script>

<div class="gs-stack gs-stack--tight">
  <Switch
    label={$t("webScreens.settings.rememberBrowser.label")}
    checked={state === "on"}
    disabled={state === "unavailable" || state === "other_tab"}
    testid="settings_remember_browser"
    onchange={(on) => controller.setRememberBrowser(on)}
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
