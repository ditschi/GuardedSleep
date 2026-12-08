import { describe, expect, it } from "vitest";
import { flush, realCore, setup, startBabyPairing } from "../../test/controller-fixtures";
import { createAdmissionRegistry } from "./admission-registry";

function withRegistry(localMode: boolean) {
  const calls: Array<{ method: string; body: string | undefined }> = [];
  const fetchFn = ((_url: string, init?: RequestInit) => {
    calls.push({
      method: init?.method ?? "GET",
      body: typeof init?.body === "string" ? init.body : undefined,
    });
    return Promise.resolve(new Response(null, { status: 204 }));
  }) as typeof fetch;
  const admission = createAdmissionRegistry({
    fetchFn,
    deriveKey: (psk) => realCore.deriveAdmissionKey(psk),
    randomBytes: (n) => Uint8Array.from({ length: n }, (_, i) => i + 1),
    // The lease is covered by the registry's own tests.
    timers: { every: () => () => undefined, after: () => () => undefined },
  });
  const t = setup({
    localMode,
    lanAddress: () => Promise.resolve({ host: "192.168.1.20", port: 8787 }),
    admission,
  });
  return { t, calls, methods: () => calls.map((c) => c.method) };
}

describe("WebController: the admission key of the baby's pairing (offline-lan, local PC mode)", () => {
  // spec: offline-lan/laptop-as-baby-unit
  it("local mode: showing the invite hands the derived key to the local binary", async () => {
    const { t, calls, methods } = withRegistry(true);
    await startBabyPairing(t);
    await flush();
    expect(methods()).toEqual(["PUT"]);
    expect(calls[0]?.body).toMatch(/^[A-Za-z0-9_-]{43}$/);
  });

  it("local mode: cancelling the pairing withdraws the key", async () => {
    const { t, methods } = withRegistry(true);
    await startBabyPairing(t);
    t.controller.cancelPairing();
    await flush();
    expect(methods()).toEqual(["PUT", "DELETE"]);
  });

  it("local mode: forgetting the pairing withdraws the key", async () => {
    const { t, methods } = withRegistry(true);
    await startBabyPairing(t);
    t.controller.forgetPairing();
    await flush();
    expect(methods()).toEqual(["PUT", "DELETE"]);
  });

  it("outside local mode nothing is sent, whatever registry the page was given", async () => {
    const { t, calls } = withRegistry(false);
    await startBabyPairing(t);
    t.controller.cancelPairing();
    await flush();
    expect(calls).toEqual([]);
  });

  it("a parent never registers a key", async () => {
    const { t, calls } = withRegistry(true);
    t.controller.chooseRole("parent");
    await flush();
    expect(calls).toEqual([]);
  });
});
