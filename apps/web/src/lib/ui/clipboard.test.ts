import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CLIPBOARD_CLEAR_MS, copySecret } from "./clipboard";

describe("copySecret", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it("empties the clipboard after a minute while the page is visible", async () => {
    const writes: string[] = [];
    const env = {
      writeText: async (v: string) => void writes.push(v),
      visible: () => true,
    };
    await copySecret("code", env);
    expect(writes).toEqual(["code"]);
    vi.advanceTimersByTime(CLIPBOARD_CLEAR_MS - 1);
    expect(writes).toEqual(["code"]);
    vi.advanceTimersByTime(1);
    expect(writes).toEqual(["code", ""]);
  });

  it("leaves the clipboard alone when the page is hidden, and swallows a refused clear", async () => {
    const writes: string[] = [];
    await copySecret("code", { writeText: async (v) => void writes.push(v), visible: () => false });
    vi.advanceTimersByTime(CLIPBOARD_CLEAR_MS);
    expect(writes).toEqual(["code"]);

    let calls = 0;
    await copySecret("code", {
      writeText: async () => {
        if (++calls > 1) throw new Error("refused");
      },
      visible: () => true,
    });
    expect(() => vi.advanceTimersByTime(CLIPBOARD_CLEAR_MS)).not.toThrow();
  });
});
