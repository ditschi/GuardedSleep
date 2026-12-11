import { afterEach, describe, expect, test, vi } from "vitest";

// The data module reads the build environment once at import, so every case imports a fresh copy.
async function load(env: Record<string, string>) {
  vi.resetModules();
  vi.unstubAllEnvs();
  for (const [key, value] of Object.entries(env)) vi.stubEnv(key, value);
  return import("./downloads");
}

afterEach(() => vi.unstubAllEnvs());

describe("closed-test opt-in link", () => {
  // spec: distribution/play-closed-test-listing
  test("is absent until the owner provides the Google Group link", async () => {
    const { CLOSED_TEST_URL } = await load({ GS_SITE_CLOSED_TEST_URL: "" });
    expect(CLOSED_TEST_URL).toBeUndefined();
  });

  test("comes from the one build setting", async () => {
    const link = "https://groups.google.com/g/example-test-programme";
    const { CLOSED_TEST_URL } = await load({ GS_SITE_CLOSED_TEST_URL: link });
    expect(CLOSED_TEST_URL).toBe(link);
  });
});
