import { describe, expect, it } from "vitest";

import { buildInfoParts, versionNameOf } from "./build-info";

describe("versionNameOf", () => {
  it("reads versionName from version.properties text", () => {
    expect(versionNameOf("# comment\nversionName=0.1.0-alpha.1\n")).toBe("0.1.0-alpha.1");
    expect(versionNameOf("versionName = 1.2.3\r\n")).toBe("1.2.3");
  });

  it("is null without a versionName", () => {
    expect(versionNameOf("# versionName=9\nother=1\n")).toBeNull();
    expect(versionNameOf("versionName=\n")).toBeNull();
  });
});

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
