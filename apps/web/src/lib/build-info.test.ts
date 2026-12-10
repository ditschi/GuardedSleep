import { describe, expect, it } from "vitest";

import { buildInfoParts } from "./build-info";

describe("buildInfoParts", () => {
  it("shortens the commit to 8 characters and keeps the date only", () => {
    expect(buildInfoParts("1.2.3", "0123456789abcdef", "2026-12-10T08:15:00+01:00")).toEqual({
      version: "1.2.3",
      commit: "01234567",
      date: "2026-12-10",
    });
  });

  it("keeps a date that is already short and an unknown commit as it is", () => {
    expect(buildInfoParts("1.2.3", "dev", "unknown")).toEqual({
      version: "1.2.3",
      commit: "dev",
      date: "unknown",
    });
  });

  it("falls back to unknown for an empty value", () => {
    expect(buildInfoParts("1.2.3", "", "")).toMatchObject({ commit: "unknown", date: "unknown" });
  });
});
