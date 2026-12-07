<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Switch from "./Switch.svelte";

  // The risky switch lives in Advanced only (`device-setup` "Risky settings only in Advanced").
  const controller = useController();
  const { settings } = controller;
</script>

<div class="gs-stack gs-stack--tight" data-testid="settings_only_local_group">
  <Switch
    label={$t("webScreens.projectServer.onlyLocal")}
    checked={$settings.onlyLocal}
    testid="settings_only_local"
    onchange={(enabled) => controller.updateSettings((s) => ({ ...s, onlyLocal: enabled }))}
  />
  <p class="gs-hint" data-testid="settings_only_local_hint">
    {$t("webScreens.projectServer.onlyLocalHint")}
  </p>
</div>
