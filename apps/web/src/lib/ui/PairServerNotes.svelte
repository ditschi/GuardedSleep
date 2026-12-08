<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import PeerHint from "./PeerHint.svelte";

  // What the pairing screens say about the servers before the first code: the project server
  // disclosure, what a baby with "only local" and no own server still needs, and the peer hint.
  type Props = { role: "baby" | "parent" };
  let { role }: Props = $props();

  const { settings } = useController();
  const usesProject = $derived($settings.projectServer !== null && !$settings.onlyLocal);
  const noOwnServer = $derived(!$settings.advancedEnabled || $settings.signalingUrls.length === 0);
  const babyNeedsLan = $derived(
    role === "baby" && $settings.projectServer !== null && $settings.onlyLocal && noOwnServer,
  );
</script>

{#if usesProject}
  <p class="gs-hint" data-testid="pair_project_disclosure">
    {$t("webScreens.projectServer.disclosure")}
  </p>
{/if}
{#if babyNeedsLan}
  <p class="gs-hint" data-testid="baby_pair_only_local_hint">
    {$t("webScreens.projectServer.babyOnlyLocalHint")}
  </p>
{/if}
<PeerHint />
