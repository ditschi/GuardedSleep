<script lang="ts">
  import { tick } from "svelte";
  import { useController, type Role } from "../lib/contract";
  import { t } from "../lib/i18n/store";
  import { link } from "../lib/router";
  import { useRouter } from "../lib/router-context";
  import Button from "../lib/ui/Button.svelte";
  import ConnectionRow from "../lib/ui/ConnectionRow.svelte";
  import Glyph from "../lib/ui/Glyph.svelte";
  import ScreenHeader from "../lib/ui/ScreenHeader.svelte";

  const controller = useController();
  const router = useRouter();
  const { app } = controller;

  // The saved connections of both roles; none while a session runs (the row is read-only then).
  const rows = $derived(
    $app.monitoring
      ? []
      : [
          ...$app.parentConnections.map((connection) => ({ role: "parent" as const, connection })),
          ...$app.babyConnections.map((connection) => ({ role: "baby" as const, connection })),
        ],
  );

  let heading: HTMLHeadingElement | undefined = $state();

  // A row tap starts monitoring, at once or after the baby's microphone check; Home follows it
  // to the monitor screen of that role.
  let startRequested = $state(false);
  $effect(() => {
    if (startRequested && $app.monitoring && $app.role !== null) {
      startRequested = false;
      router.navigate(`/${$app.role}`);
    }
  });

  // The forgotten row is gone, so the focus goes to the screen heading.
  function focusHeading(): void {
    void tick().then(() => heading?.focus());
  }

  // The role is set before the route changes, so the pairing screen already sees it. Modified
  // clicks (new tab) keep the browser's behaviour.
  function choose(event: MouseEvent, role: Role, path: string): void {
    if (event.defaultPrevented || event.button !== 0) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    controller.chooseRole(role);
    router.navigate(path);
  }
</script>

<div class="gs-screen" data-screen="role">
  <ScreenHeader>
    {#snippet brand()}
      <span class="gs-brand">
        <img src="/logo.svg" width="28" height="28" alt="" data-testid="brand_mark" />
        {$t("native.ui.common.appName")}
      </span>
    {/snippet}
    {#snippet actions()}
      <a
        class="gs-icon-btn"
        href="/settings"
        use:link={router}
        data-testid="settings_gear"
        aria-label={$t("layout.settingsAria")}
      >
        <Glyph name="settings" />
      </a>
    {/snippet}
  </ScreenHeader>

  <div class="gs-stack gs-stack--tight">
    <h1 tabindex="-1" bind:this={heading} data-route-heading data-testid="role_title">
      {$t("webScreens.role.title")}
    </h1>
    <p class="gs-muted" data-testid="role_order_hint">{$t("webScreens.role.subtitle")}</p>
  </div>

  {#if rows.length > 0}
    <section class="gs-stack gs-stack--tight" aria-labelledby="role-connections">
      <h2 id="role-connections" class="gs-group__title">{$t("native.ui.connections.title")}</h2>
      {#each rows as { role, connection } (`${role}_${connection.id}`)}
        <ConnectionRow
          {role}
          {connection}
          today={$app.todayEpochDay}
          onforgotten={focusHeading}
          onstarted={() => (startRequested = true)}
        />
        <!-- A baby device has no other control that says "start"; it does what its row does. -->
        {#if role === "baby"}
          <Button
            block
            testid="home_baby_start"
            onclick={() => {
              controller.startConnection(role, connection.id);
              startRequested = true;
            }}
          >
            {$t("native.ui.home.startBaby")}
          </Button>
        {/if}
      {/each}
    </section>
  {/if}

  <nav class="gs-stack" aria-label={$t("webScreens.role.navLabel")}>
    <a
      class="gs-role-card"
      data-role="baby"
      href="/baby/pair"
      data-testid="role_baby"
      onclick={(event) => choose(event, "baby", "/baby/pair")}
    >
      <span class="gs-role-card__icon"><Glyph name="moon" /></span>
      <span class="gs-role-card__text">
        <span class="gs-role-card__title">{$t("native.ui.role.baby.title")}</span>
        <span class="gs-muted">{$t("native.ui.role.baby.hint")}</span>
      </span>
    </a>
    <a
      class="gs-role-card"
      data-role="parent"
      href="/parent/pair"
      data-testid="role_parent"
      onclick={(event) => choose(event, "parent", "/parent/pair")}
    >
      <span class="gs-role-card__icon"><Glyph name="bell" /></span>
      <span class="gs-role-card__text">
        <span class="gs-role-card__title">{$t("native.ui.role.parent.title")}</span>
        <span class="gs-muted">{$t("native.ui.role.parent.hint")}</span>
      </span>
    </a>
  </nav>

  <p class="gs-note gs-note--end" data-testid="role_privacy_note">
    <Glyph name="shield" />
    <span>{$t("native.ui.home.privacy")}</span>
  </p>
</div>
