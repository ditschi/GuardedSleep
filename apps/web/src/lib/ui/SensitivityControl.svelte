<script lang="ts">
  import { NoiseChoices, useController, type GateWarningUi } from "../contract";
  import type { MessageKey } from "../i18n/keys";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import { dbfsOf, sensitivityOf, thresholdOf } from "./sensitivity";

  // The parent's "Sensitivity" control (`parent-adjusts-sensitivity`). Every decision (the rate
  // limit, the 11 s window, the warning lines, the relation) is the core's and reaches this through
  // the parent model; this only draws it and hands the chosen values to the controller.
  const controller = useController();
  const { parent } = controller;

  const s = $derived($parent.sensitivity);

  let open = $state(false);
  // The slider position and hold being chosen; they start at the baby device's values.
  let position = $state(50);
  let hold = $state<number>(NoiseChoices.holdSeconds[2]);
  $effect(() => {
    const values = s.values;
    if (values === null) return;
    position = sensitivityOf(values.threshold);
    hold = values.holdSeconds;
  });

  const chosenThreshold = $derived(thresholdOf(position));
  const chosenWarning = $derived(
    controller.gateWarning({ threshold: chosenThreshold, holdMs: hold * 1000 }),
  );

  const WARNING_KEY: Record<Exclude<GateWarningUi, "none">, MessageKey> = {
    alerts_late: "native.ui.gate.warnAlertsLate",
    may_not_hear_quiet_crying: "native.ui.gate.warnQuiet",
  };
  const REQUEST_KEY = {
    pending: "native.ui.sensitivity.pending",
    applied: "native.ui.sensitivity.applied",
    failed: "native.ui.sensitivity.failed",
  } as const satisfies Record<string, MessageKey>;
  const RELATION_KEY = {
    more_sensitive: "native.ui.sensitivity.relationMore",
    same: "native.ui.sensitivity.relationSame",
    less_sensitive: "native.ui.sensitivity.relationLess",
  } as const satisfies Record<string, MessageKey>;

  function apply(): void {
    controller.requestNoiseGate({ threshold: chosenThreshold, holdMs: hold * 1000 });
  }
</script>

{#if s.warning !== "none"}
  <!-- Stays while the value is risky, with the control closed too; colours are safety tokens. -->
  <p class="gs-sensitivity-chip" data-testid="parent_sensitivity_warning_chip">
    {$t(WARNING_KEY[s.warning])}
  </p>
{/if}

{#if s.button !== "hidden"}
  <div class="gs-stack gs-stack--tight" data-testid="parent_sensitivity">
    <Button
      variant="outline"
      block
      testid="parent_sensitivity_button"
      disabled={s.button === "disabled_needs_reconnect"}
      expanded={s.button === "enabled" ? open : undefined}
      onclick={() => (open = !open)}
    >
      {$t("native.ui.sensitivity.button")}
    </Button>

    {#if s.button === "disabled_needs_reconnect"}
      <p class="gs-hint" data-testid="parent_sensitivity_needs_reconnect">
        {$t("native.ui.sensitivity.needsReconnect")}
      </p>
    {:else}
      {#if open}
        <p data-testid="parent_sensitivity_values">
          {$t("native.ui.gateBoard.values", {
            dbfs: Math.round(dbfsOf(position)),
            seconds: hold,
          })}
        </p>
        <label for="parent-sensitivity-slider">{$t("native.ui.settings.sensitivity")}</label>
        <input
          id="parent-sensitivity-slider"
          class="gs-range"
          type="range"
          min="0"
          max="100"
          step="5"
          value={position}
          data-testid="parent_sensitivity_slider"
          onchange={(e) => (position = Number(e.currentTarget.value))}
        />
        <div class="gs-range-labels" aria-hidden="true">
          <span>{$t("native.ui.settings.lessSensitive")}</span>
          <span>{$t("native.ui.settings.moreSensitive")}</span>
        </div>
        <span id="parent-sensitivity-hold-label">{$t("native.ui.settings.holdLabel")}</span>
        <div class="gs-choice-row" role="group" aria-labelledby="parent-sensitivity-hold-label">
          {#each NoiseChoices.holdSeconds as seconds (seconds)}
            <Button
              variant="outline"
              testid={`parent_sensitivity_hold_${seconds}`}
              pressed={hold === seconds}
              onclick={() => (hold = seconds)}
            >
              {$t("native.ui.common.secondsShort", { seconds })}
            </Button>
          {/each}
        </div>
        {#if chosenWarning !== "none"}
          <p class="gs-sensitivity-choice-warning" data-testid="parent_sensitivity_choice_warning">
            {$t(WARNING_KEY[chosenWarning])}
          </p>
        {/if}
        <Button testid="parent_sensitivity_apply" block onclick={apply}>
          {$t("native.ui.sensitivity.apply")}
        </Button>
      {/if}
      {#if s.request !== null}
        <p role="status" data-testid="parent_sensitivity_request">{$t(REQUEST_KEY[s.request])}</p>
      {/if}
      {#if s.tooSoon}
        <p role="status" data-testid="parent_sensitivity_too_soon">
          {$t("native.ui.sensitivity.tooSoon")}
        </p>
      {/if}
      {#if s.ownSettingStatement}
        <p class="gs-hint" data-testid="parent_sensitivity_own">
          {$t("native.ui.sensitivity.ownSetting")}
        </p>
      {/if}
      {#if s.relation !== null}
        <p class="gs-hint" data-testid="parent_sensitivity_relation">
          {$t(RELATION_KEY[s.relation])}
        </p>
      {/if}
      {#if s.undoAvailable}
        <Button
          variant="outline"
          testid="parent_sensitivity_undo"
          onclick={() => controller.undoNoiseGate()}
        >
          {$t("native.ui.sensitivity.undo")}
        </Button>
      {/if}
    {/if}
  </div>
{/if}
