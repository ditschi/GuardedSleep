import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { VitePWA } from "vite-plugin-pwa";
import { defineConfig } from "vitest/config";
import { cspPlugin } from "./csp/csp";
import { versionNameOf } from "./src/lib/build-info";

/** The env value (same names as the Android build), else `git <args>`, else the fallback. */
function gitValue(env: string, args: string[], fallback: string): string {
  const fromEnv = process.env[env]?.trim();
  if (fromEnv) return fromEnv;
  try {
    return (
      execFileSync("git", args, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim() ||
      fallback
    );
  } catch {
    // No git or no repository (a Docker build context): the build must not fail for it.
    return fallback;
  }
}

const pkg = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")) as {
  version: string;
};

/** GS_VERSION, else versionName of apps/android/version.properties (absent in Docker), else package.json. */
function productVersion(): string {
  const fromEnv = process.env.GS_VERSION?.trim();
  if (fromEnv) return fromEnv;
  try {
    const text = readFileSync(new URL("../android/version.properties", import.meta.url), "utf8");
    return versionNameOf(text) ?? pkg.version;
  } catch {
    return pkg.version;
  }
}

// Plain Vite + Svelte 5, no SvelteKit (rebuild-web-client design.md).
export default defineConfig({
  // Build identity for Settings > About (src/lib/build-info.ts); values are JSON-encoded source
  // text. https://vite.dev/config/shared-options#define
  define: {
    __GS_VERSION__: JSON.stringify(productVersion()),
    __GS_GIT_COMMIT__: JSON.stringify(gitValue("GS_GIT_COMMIT", ["rev-parse", "HEAD"], "dev")),
    __GS_GIT_COMMIT_TIME__: JSON.stringify(
      gitValue("GS_GIT_COMMIT_TIME", ["log", "-1", "--format=%cI"], "unknown"),
    ),
  },
  plugins: [
    cspPlugin(),
    svelte(),
    VitePWA({
      registerType: "autoUpdate",
      // No inline registration script (CSP: no inline scripts); main.ts registers the worker.
      injectRegister: false,
      includeAssets: ["favicon.svg", "favicon-16.svg", "apple-touch-icon.png", "robots.txt"],
      manifest: {
        name: "GuardedSleep",
        short_name: "GuardedSleep",
        description: "GuardedSleep: a privacy-first baby monitor",
        theme_color: "#000000",
        background_color: "#000000",
        display: "standalone",
        start_url: "/",
        icons: [
          { src: "/pwa-192.png", sizes: "192x192", type: "image/png" },
          { src: "/pwa-512.png", sizes: "512x512", type: "image/png" },
          {
            src: "/pwa-512-maskable.png",
            sizes: "512x512",
            type: "image/png",
            purpose: "maskable",
          },
        ],
      },
      workbox: {
        // woff2: the bundled typeface must work offline too (local PC mode).
        globPatterns: ["**/*.{js,css,html,ico,png,svg,wasm,webmanifest,woff2}"],
        // History API routes (/baby, /parent, …) all serve the shell when offline.
        navigateFallback: "/index.html",
        runtimeCaching: [],
      },
      devOptions: { enabled: false },
      // Icons are generated from public/logo.svg (copy of docs/brand/logo.svg) by
      // pwa-assets.config.ts at build time.
      // https://vite-pwa-org.netlify.app/assets-generator/integrations.html
      pwaAssets: { config: true, includeHtmlHeadLinks: false, overrideManifestIcons: false },
    }),
  ],
  // `just dev` and the Playwright config expect the dev server on 5173; fail instead of drifting.
  server: { port: 5173, strictPort: true },
  // Svelte 5 under Vitest: resolve the browser build (mount does not exist in the server build).
  resolve: {
    conditions: process.env.VITEST ? ["browser"] : undefined,
  },
  test: {
    include: ["src/**/*.test.ts", "csp/**/*.test.ts"],
    environment: "jsdom",
    setupFiles: ["src/test/setup.ts"],
  },
});
