<script lang="ts">
  import { useController, type AlertSettingUi } from "../contract";
  import { t } from "../i18n/store";
  import { acknowledgeRisk } from "./alert-setting-actions";
  import { alertStateLine, includesSetting } from "./alert-setting-view";
  import AlertChoices from "./AlertChoices.svelte";
  import Button from "./Button.svelte";
  import CustomAlertEditor from "./CustomAlertEditor.svelte";
  import RiskyWarning from "./RiskyWarning.svelte";

  /**
   * Monitor: the running setting in one line, and the quick switch under it. The switch changes
   * the running session only and is never stored. A setting without sound whose warning was not
   * seen yet is applied at once and the warning shows in the panel (it never blocks the choice); a
   * seen one closes the panel like any other. The panel is not modal: the status above stays
   * readable, and the chip only opens it.
   */
  type Props = { running: AlertSettingUi };
  let { running }: Props = $props();

  const controller = useController();
  const settings = controller.settings;

  let open = $state(false);
  let editingCustom = $state(false);
  let warned = $state(false);

  function close(): void {
    open = false;
    editingCustom = false;
    warned = false;
  }

  function apply(setting: AlertSettingUi, seen: boolean): void {
    controller.switchSessionAlertSetting(setting);
    acknowledgeRisk(controller, setting);
    editingCustom = false;
    warned = !seen;
    if (seen) close();
  }

  function choose(setting: AlertSettingUi): void {
    const seen =
      !controller.alertSettingRisky(setting) ||
      includesSetting($settings.acknowledgedRiskyWarnings, setting);
    apply(setting, seen);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") close();
  }
</script>

<div class="gs-stack gs-stack--tight">
  <Button
    variant="text"
    testid="alert_setting_chip"
    label={`${alertStateLine(running, $t)}. ${$t("native.ui.alertSetting.chipTitle")}`}
    onclick={() => (open = true)}
  >
    <span data-testid="alert_state_line">{alertStateLine(running, $t)}</span>
  </Button>
  {#if open}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -- Escape is a convenience on the group; the Close button is the keyboard path -->
    <div
      class="gs-stack gs-stack--tight"
      role="group"
      aria-label={$t("native.ui.alertSetting.title")}
      data-testid="alert_setting_sheet"
      {onkeydown}
    >
      <AlertChoices
        current={running}
        customOpen={editingCustom}
        onchoose={choose}
        onopencustom={() => (editingCustom = true)}
      />
      {#if editingCustom}
        <CustomAlertEditor
          initial={running}
          onsave={(setting) => {
            // The editor showed the warning while the pair was set.
            apply(setting, true);
          }}
        />
      {:else if warned}
        <RiskyWarning />
      {/if}
      <Button variant="text" testid="alert_setting_sheet_close" onclick={close}>
        {$t("native.ui.common.close")}
      </Button>
    </div>
  {/if}
</div>
