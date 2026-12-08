<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Banner from "./Banner.svelte";

  // The other device still announces the project server while this one is set to only local.
  const { app } = useController();
</script>

{#if $app.onlyLocalPeerHint}
  <Banner
    tone="warn"
    message={$t("webScreens.projectServer.peerHint")}
    testid="only_local_peer_hint"
  />
{/if}
