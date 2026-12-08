import { describe, expect, it } from "vitest";
import { flush, realCore } from "../../test/controller-fixtures";
import { FakeTime } from "../../test/fake-time";
import { createAdmissionRegistry } from "./admission-registry";
import { LEASE_RENEW_MS } from "./admission-lease";
import { encodeBase64Url } from "./encoding";

const pskOf = (fill: number): string => encodeBase64Url(new Uint8Array(32).fill(fill));
const PSK_A = pskOf(1);
const PSK_B = pskOf(2);

interface Call {
  method: string;
  url: string;
  body: string | undefined;
  keepalive: boolean | undefined;
}

function setup(options: { failing?: boolean } = {}) {
  const calls: Call[] = [];
  const time = new FakeTime();
  let counter = 0;
  const fetchFn = ((url: string, init?: RequestInit) => {
    calls.push({
      method: init?.method ?? "GET",
      url,
      body: typeof init?.body === "string" ? init.body : undefined,
      keepalive: init?.keepalive,
    });
    return options.failing
      ? Promise.reject(new Error("down"))
      : Promise.resolve(new Response(null, { status: 204 }));
  }) as typeof fetch;
  const registry = createAdmissionRegistry({
    fetchFn,
    deriveKey: (psk) => realCore.deriveAdmissionKey(psk),
    randomBytes: (n) => Uint8Array.from({ length: n }, () => ++counter % 251),
    timers: time,
  });
  return { registry, calls, time };
}

/** One `use`, then one lease interval: the PUT and its renewal. */
async function useThenRenewOnce(t: ReturnType<typeof setup>): Promise<void> {
  t.registry.use(PSK_A);
  await flush();
  t.time.advance(LEASE_RENEW_MS);
  await flush();
  expect(t.calls.map((c) => c.method)).toEqual(["PUT", "PUT"]);
}

describe("admission registry (offline-lan, local PC mode)", () => {
  // spec: offline-lan/laptop-as-baby-unit
  it("PUTs the derived admission key, never the PSK, under an opaque handle", async () => {
    const t = setup();
    t.registry.use(PSK_A);
    await flush();
    expect(t.calls).toHaveLength(1);
    const [put] = t.calls;
    expect(put?.method).toBe("PUT");
    expect(put?.url).toMatch(/^\/admission\/[A-Za-z0-9_-]{22}$/);
    expect(put?.body).toBe(realCore.deriveAdmissionKey(PSK_A));
    expect(put?.body).not.toBe(PSK_A);
    expect(put?.url).not.toContain(PSK_A);
  });

  it("renews the same key under the same handle every lease interval", async () => {
    const t = setup();
    await useThenRenewOnce(t);
    expect(t.calls[1]?.url).toBe(t.calls[0]?.url);
    expect(t.calls[1]?.body).toBe(t.calls[0]?.body);
  });

  it("the same pairing again changes nothing: the LAN socket of a connected phone stays open", async () => {
    const t = setup();
    t.registry.use(PSK_A);
    t.registry.use(PSK_A);
    await flush();
    expect(t.calls.map((c) => c.method)).toEqual(["PUT"]);
  });

  it("release sends DELETE for the handle and stops renewing", async () => {
    const t = setup();
    t.registry.use(PSK_A);
    await flush();
    t.registry.release();
    await flush();
    expect(t.calls.map((c) => c.method)).toEqual(["PUT", "DELETE"]);
    expect(t.calls[1]?.url).toBe(t.calls[0]?.url);
    expect(t.calls[1]?.keepalive).toBe(true);
    t.time.advance(LEASE_RENEW_MS * 3);
    await flush();
    expect(t.calls).toHaveLength(2);
  });

  it("another pairing replaces the first: DELETE the old handle, PUT the new key", async () => {
    const t = setup();
    t.registry.use(PSK_A);
    await flush();
    t.registry.use(PSK_B);
    await flush();
    expect(t.calls.map((c) => c.method)).toEqual(["PUT", "DELETE", "PUT"]);
    expect(t.calls[2]?.url).not.toBe(t.calls[0]?.url);
    expect(t.calls[2]?.body).toBe(realCore.deriveAdmissionKey(PSK_B));
  });

  it("release without a key sends nothing; a bad PSK registers nothing", async () => {
    const t = setup();
    t.registry.release();
    t.registry.use("not base64url!");
    await flush();
    expect(t.calls).toEqual([]);
  });

  it("an unreachable binary is not an error: the next lease tick tries again", async () => {
    const t = setup({ failing: true });
    await useThenRenewOnce(t);
  });
});
