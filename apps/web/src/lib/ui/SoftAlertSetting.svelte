<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Switch from "./Switch.svelte";

  // The choices of `parent-alerts` "Soft alert setting"; the core ignores any other value.
  const WINDOW_CHOICES = [5, 10, 20, 30] as const;

  const controller = useController();
  const { settings } = controller;

  function chooseWindow(event: Event): void {
    const minutes = Number((event.currentTarget as HTMLSelectElement).value);
    controller.updateSettings((s) => ({ ...s, softAlertWindowMin: minutes }));
  }
</script>

<div class="gs-stack gs-stack--tight" data-testid="settings_soft_alert">
  <Switch
    label={$t("native.ui.softAlert.switch")}
    checked={$settings.softAlertEnabled}
    testid="soft_alert_switch"
    onchange={(enabled) => controller.updateSettings((s) => ({ ...s, softAlertEnabled: enabled }))}
  />
  <p class="gs-hint" data-testid="soft_alert_explainer">{$t("native.ui.softAlert.description")}</p>
  <label for="settings-soft-alert-window">{$t("native.ui.softAlert.window")}</label>
  <select
    id="settings-soft-alert-window"
    class="gs-select"
    data-testid="soft_alert_window"
    value={String($settings.softAlertWindowMin)}
    onchange={chooseWindow}
  >
    {#each WINDOW_CHOICES as minutes (minutes)}
      <option value={String(minutes)}>{$t("native.ui.snooze.minutes", { minutes })}</option>
    {/each}
  </select>
</div>
