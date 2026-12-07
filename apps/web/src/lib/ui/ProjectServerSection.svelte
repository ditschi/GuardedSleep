<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import PeerHint from "./PeerHint.svelte";

  // `device-setup` "The project server is disclosed where it is used": one plain sentence in
  // Basic, the operator facts one tap away, and a line that says when the switch turned it off.
  const controller = useController();
  const { settings } = controller;

  let whoOpen = $state(false);
</script>

{#if $settings.projectServer}
  {@const info = $settings.projectServer}
  <div class="gs-stack gs-stack--tight" data-testid="settings_project">
    {#if $settings.onlyLocal}
      <p class="gs-hint" data-testid="settings_project_off">
        {$t("webScreens.projectServer.off")}
      </p>
    {:else}
      <p class="gs-hint" data-testid="settings_project_disclosure">
        {$t("webScreens.projectServer.disclosure")}
      </p>
      <Button
        variant="text"
        expanded={whoOpen}
        testid="settings_project_who"
        onclick={() => (whoOpen = !whoOpen)}
      >
        {$t("webScreens.projectServer.who")}
      </Button>
      {#if whoOpen}
        <div class="gs-stack gs-stack--tight">
          <span data-testid="settings_project_operator">
            {$t("webScreens.projectServer.operator", {
              operator: info.operator,
              country: info.country,
            })}
          </span>
          <a
            href={info.privacyPolicy}
            target="_blank"
            rel="noopener noreferrer"
            data-testid="settings_project_privacy"
          >
            {$t("webScreens.projectServer.privacy")}
          </a>
          <a
            href={info.imprint}
            target="_blank"
            rel="noopener noreferrer"
            data-testid="settings_project_imprint"
          >
            {$t("webScreens.projectServer.imprint")}
          </a>
        </div>
      {/if}
    {/if}
    <PeerHint />
  </div>
{/if}
