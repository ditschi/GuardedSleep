<script lang="ts">
  import { onDestroy } from "svelte";
  import {
    provideController,
    provideScanner,
    type AppController,
    type CodeScanner,
  } from "./lib/contract";
  import { directionOf, resolveLocale } from "./lib/i18n/bundles";
  import { locale, t } from "./lib/i18n/store";
  import PageAttention from "./lib/ui/PageAttention.svelte";
  import { createRouter, documentTitle, focusRouteHeading, type RouteId } from "./lib/router";
  import { provideRouter } from "./lib/router-context";
  import { persistNightSettings } from "./lib/night-mode";
  import { createNightClock } from "./lib/platform/night-clock";
  import { applyTheme, resolveTheme } from "./lib/theme";
  import BabyMonitorScreen from "./screens/BabyMonitorScreen.svelte";
  import BabyPairScreen from "./screens/BabyPairScreen.svelte";
  import ParentMonitorScreen from "./screens/ParentMonitorScreen.svelte";
  import PlacesFullScreen from "./screens/PlacesFullScreen.svelte";
  import RemovedScreen from "./screens/RemovedScreen.svelte";
  import ParentPairScreen from "./screens/ParentPairScreen.svelte";
  import RoleScreen from "./screens/RoleScreen.svelte";
  import SettingsScreen from "./screens/SettingsScreen.svelte";
  import StatusBar from "./lib/ui/StatusBar.svelte";
  import { monitorMore } from "./lib/ui/monitor-more";

  let { controller, scanner }: { controller: AppController; scanner?: CodeScanner } = $props();

  // The controller never changes for the lifetime of the page, so it is read once.
  // svelte-ignore state_referenced_locally -- the controller prop is fixed for the page's life
  provideController(controller);
  // svelte-ignore state_referenced_locally -- the controller prop is fixed for the page's life
  const { app, settings, parent } = controller;

  // svelte-ignore state_referenced_locally -- the scanner prop is fixed for the page's life
  provideScanner(scanner);

  // Night mode resolved against the device clock (the platform layer); the effects below apply it.
  const night = createNightClock(settings);

  const router = createRouter(window);
  const route = router.route;
  provideRouter(router);
  onDestroy(() => router.destroy());

  let main: HTMLElement | undefined = $state();

  // The tab title follows the route and the locale.
  $effect(() => {
    document.title = documentTitle($route, $t);
  });

  // Focus moves to the screen heading when the route changes, not on the first load (the browser's
  // own focus handling applies there) and not when only the locale changes.
  let lastRoute: RouteId | undefined;
  $effect(() => {
    const id = $route.id;
    if (lastRoute !== undefined && id !== lastRoute && main) focusRouteHeading(main);
    lastRoute = id;
  });

  // The monitoring screens only exist while this device monitors in that role. Pairing material
  // lives in memory, so a reload (or a stopped session) lands on the start screen.
  $effect(() => {
    const id = $route.id;
    const role = id === "baby" ? "baby" : id === "parent" ? "parent" : null;
    // The places-full notice stands in for the monitor and needs no running session.
    const noticeUp = role === "parent" && ($parent.placesFull || $parent.removed);
    if (role !== null && !noticeUp && !($app.role === role && $app.monitoring)) {
      router.navigate("/", { replace: true });
    }
  });

  // Settings opened over the monitor end with it: monitoring stopping under /settings lands on
  // Home. Settings opened from Home (not monitoring) stays where it is.
  let wasMonitoring = $app.monitoring;
  $effect(() => {
    const monitoring = $app.monitoring;
    if (wasMonitoring && !monitoring && $route.id === "settings") {
      router.navigate("/", { replace: true });
    }
    wasMonitoring = monitoring;
  });

  // Settings drive the language (null = follow the browser) and the theme; the baby device
  // switches to the dim theme while it monitors.
  $effect(() => {
    locale.set(resolveLocale($settings.language, navigator.languages));
  });
  $effect(() => {
    const onBabyScreen = $route.id === "babyPair" || $route.id === "baby";
    const dim = $app.role === "baby" && ($app.monitoring || onBabyScreen);
    const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
    applyTheme(
      document,
      resolveTheme($settings.theme, prefersDark, dim),
      $night && $app.role !== "baby",
    );
  });
  // The choice is remembered for the next visit; theme-boot.js reads it before first paint.
  $effect(() => {
    persistNightSettings(localStorage, $settings);
  });
  $effect(() => {
    document.documentElement.lang = $locale;
    document.documentElement.dir = directionOf($locale);
  });
</script>

<PageAttention />
<a class="gs-skip" href="#main">{$t("webShell.skipToContent")}</a>
<main id="main" bind:this={main}>
  {#if $app.role === "parent" && $app.monitoring && !$parent.placesFull && !$parent.removed && ($route.id === "parent" || $route.id === "settings")}
    <!-- Every parent screen shows the status bar while monitoring, Settings and sheets included. -->
    <div class="gs-statusbar-slot">
      <StatusBar onmore={$route.id === "parent" ? ($monitorMore ?? undefined) : undefined} />
    </div>
  {/if}
  {#if $route.id === "role"}
    <RoleScreen />
  {:else if $route.id === "babyPair"}
    <BabyPairScreen />
  {:else if $route.id === "baby"}
    <BabyMonitorScreen />
  {:else if $route.id === "parentPair"}
    <ParentPairScreen />
  {:else if $route.id === "parent"}
    {#if $parent.removed}
      <RemovedScreen />
    {:else if $parent.placesFull}
      <PlacesFullScreen />
    {:else}
      <ParentMonitorScreen />
    {/if}
  {:else}
    <SettingsScreen />
  {/if}
</main>
