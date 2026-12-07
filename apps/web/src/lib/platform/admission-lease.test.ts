import { describe, expect, it, vi } from "vitest";
import type { Timers } from "./clock";
import { startLease } from "./admission-lease";

function fakeTimers() {
  const every: { fn: () => void; ms: number; cancelled: boolean }[] = [];
  const timers: Timers = {
    every(fn, ms) {
      const entry = { fn, ms, cancelled: false };
      every.push(entry);
      return () => {
        entry.cancelled = true;
      };
    },
    after() {
      throw new Error("not used");
    },
  };
  return { every, timers };
}

describe("startLease", () => {
  it("renews every 10 seconds by default", () => {
    // spec: offline-lan/page-still-open
    const { every, timers } = fakeTimers();
    const renew = vi.fn(() => Promise.resolve());
    startLease(renew, undefined, timers);
    expect(every).toHaveLength(1);
    expect(every[0]?.ms).toBe(10_000);
    every[0]?.fn();
    every[0]?.fn();
    expect(renew).toHaveBeenCalledTimes(2);
  });

  it("stops renewing when cancelled, so the server drops the key", () => {
    // spec: offline-lan/tab-killed-without-cleanup
    const { every, timers } = fakeTimers();
    const stop = startLease(
      vi.fn(() => Promise.resolve()),
      5_000,
      timers,
    );
    expect(every[0]?.ms).toBe(5_000);
    stop();
    expect(every[0]?.cancelled).toBe(true);
  });

  it("keeps renewing after a failed renewal (the next tick retries)", async () => {
    const { every, timers } = fakeTimers();
    const renew = vi
      .fn<() => Promise<void>>()
      .mockRejectedValueOnce(new Error("loopback down"))
      .mockResolvedValue(undefined);
    startLease(renew, undefined, timers);
    every[0]?.fn();
    await Promise.resolve();
    every[0]?.fn();
    expect(renew).toHaveBeenCalledTimes(2);
    expect(every[0]?.cancelled).toBe(false);
  });
});
