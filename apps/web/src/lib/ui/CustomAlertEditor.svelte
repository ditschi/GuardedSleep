<script lang="ts">
  import { untrack } from "svelte";
  import { useController, type AlertSettingUi, type ChannelPlanUi } from "../contract";
  import { t } from "../i18n/store";
  import { choiceSlug, choiceText, customChoices } from "./alert-setting-view";
  import Button from "./Button.svelte";
  import RiskyWarning from "./RiskyWarning.svelte";

  /**
   * The two Custom controls and the save. Offers Off and every delay the core lists (Now is the
   * delay 0); validity is the core's answer, so a refused pair disables the save and says why. The
   * warning for a missing sound shows as soon as the pair is valid and risky.
   */
  type Props = {
    initial: AlertSettingUi;
    onsave: (setting: AlertSettingUi) => void;
  };

  let { initial, onsave }: Props = $props();

  const controller = useController();
  const choices = customChoices(controller.alertDelaysMs());
  const channels = [
    { slug: "vibration", label: "native.ui.alertSetting.customVibration" },
    { slug: "sound", label: "native.ui.alertSetting.customSound" },
  ] as const;

  // The editor starts from the setting it was opened with and then owns its own choice.
  let vibration = $state<ChannelPlanUi>(untrack(() => copyPlan(initial.vibration)));
  let sound = $state<ChannelPlanUi>(untrack(() => copyPlan(initial.sound)));
  const valid = $derived(controller.customAlertSetting(vibration, sound));
  const risky = $derived(valid !== null && controller.alertSettingRisky(valid));
  const picked = $derived({ vibration, sound });

  function copyPlan(plan: ChannelPlanUi): ChannelPlanUi {
    return { on: plan.on, delayMs: plan.delayMs };
  }

  function choose(slug: "vibration" | "sound", plan: ChannelPlanUi): void {
    if (slug === "vibration") vibration = plan;
    else sound = plan;
  }
</script>

<div class="gs-stack gs-stack--tight" data-testid="alert_custom_editor">
  {#each channels as channel (channel.slug)}
    <fieldset class="gs-group" data-testid={`alert_custom_${channel.slug}`}>
      <legend>{$t(channel.label)}</legend>
      {#each choices as plan (choiceSlug(plan))}
        <label class="gs-choice">
          <input
            type="radio"
            name={`alert-custom-${channel.slug}`}
            checked={plan.on === picked[channel.slug].on &&
              plan.delayMs === picked[channel.slug].delayMs}
            data-testid={`alert_custom_${channel.slug}_${choiceSlug(plan)}`}
            onclick={() => choose(channel.slug, plan)}
          />
          <span>{choiceText(plan, $t)}</span>
        </label>
      {/each}
    </fieldset>
  {/each}
  {#if valid === null}
    <p class="gs-hint" data-testid="alert_custom_needs_now">
      {$t("native.ui.alertSetting.customNeedsNow")}
    </p>
  {:else if risky}
    <RiskyWarning />
  {/if}
  <Button
    testid="alert_custom_save"
    disabled={valid === null}
    onclick={() => valid && onsave(valid)}
  >
    {$t("native.ui.alertSetting.customSave")}
  </Button>
</div>
