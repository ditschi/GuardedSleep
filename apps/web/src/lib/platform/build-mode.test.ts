import { describe, expect, it } from "vitest";
// The files that decide how the shipped bundle is built are read as text, so they cannot drift.
import dockerfile from "../../../../../docker/web/Dockerfile?raw";
import prodServer from "../../../../e2e/tests/utils/prod-server.ts?raw";
import { PROJECT_SERVER } from "../public-lists/generated/public-lists";
import { devSignalingUrl, loopbackAllowed, projectServerEnabled } from "./build-mode";

describe("loopbackAllowed", () => {
  it("is on for the dev server and the E2E build only", () => {
    expect(loopbackAllowed({ DEV: true, MODE: "development" })).toBe(true);
    expect(loopbackAllowed({ DEV: false, MODE: "e2e" })).toBe(true);
  });

  it("is never on in production mode", () => {
    expect(loopbackAllowed({ DEV: false, MODE: "production" })).toBe(false);
  });

  it("is never on in staging mode", () => {
    expect(loopbackAllowed({ DEV: false, MODE: "staging" })).toBe(false);
  });

  it("the web image builds in production mode and only the E2E server builds in e2e mode", () => {
    expect(dockerfile).toMatch(/ARG WEB_BUILD_MODE=production/);
    expect(dockerfile).toMatch(/vite build --mode "\$WEB_BUILD_MODE"/);
    // Only production and staging pass the Dockerfile's mode check; e2e and development never do.
    expect(dockerfile).toMatch(/production\|staging\)/);
    expect(dockerfile).not.toMatch(/--mode e2e/);
    expect(prodServer).toMatch(/"--mode",\s*"e2e"/);
    // The E2E bundle never lands in the directory a release or the image ships.
    expect(prodServer).toMatch(/"--outDir",\s*"dist-e2e"/);
    expect(prodServer).toMatch(/apps\/web\/dist-e2e"/);
    expect(prodServer).not.toMatch(/apps\/web\/dist"/);
  });
});

describe("projectServerEnabled", () => {
  const official = "true";
  it("is on for a production build of the official deployment only (task 6.2)", () => {
    expect(PROJECT_SERVER.live).toBe(true);
    expect(
      projectServerEnabled({
        DEV: false,
        MODE: "production",
        VITE_GS_OFFICIAL_DEPLOYMENT: official,
      }),
    ).toBe(true);
    expect(projectServerEnabled({ DEV: false, MODE: "production" })).toBe(false);
  });

  it("is on for dev and E2E builds only together with the official-deployment flag", () => {
    expect(
      projectServerEnabled({
        DEV: true,
        MODE: "development",
        VITE_GS_OFFICIAL_DEPLOYMENT: official,
      }),
    ).toBe(true);
    expect(
      projectServerEnabled({ DEV: false, MODE: "e2e", VITE_GS_OFFICIAL_DEPLOYMENT: official }),
    ).toBe(true);
    expect(projectServerEnabled({ DEV: true, MODE: "development" })).toBe(false);
  });

  it("is on for a staging build only together with the official-deployment flag", () => {
    expect(
      projectServerEnabled({ DEV: false, MODE: "staging", VITE_GS_OFFICIAL_DEPLOYMENT: official }),
    ).toBe(true);
    expect(projectServerEnabled({ DEV: false, MODE: "staging" })).toBe(false);
  });

  it("the release value is tied to the data entry being live", () => {
    const releaseOn = projectServerEnabled({
      DEV: false,
      MODE: "production",
      VITE_GS_OFFICIAL_DEPLOYMENT: official,
    });
    expect(releaseOn).toBe(PROJECT_SERVER.live);
  });
});

describe("devSignalingUrl", () => {
  it("is the TLS front of `just dev` on a host name, overridable, and only in the dev server", () => {
    expect(devSignalingUrl({ DEV: true })).toBe("wss://localhost:8788");
    expect(devSignalingUrl({ DEV: true, VITE_GS_DEV_SIGNALING_URL: "wss://localhost:9000" })).toBe(
      "wss://localhost:9000",
    );
    expect(devSignalingUrl({ DEV: false, VITE_GS_DEV_SIGNALING_URL: "wss://localhost:9000" })).toBe(
      null,
    );
  });
});
