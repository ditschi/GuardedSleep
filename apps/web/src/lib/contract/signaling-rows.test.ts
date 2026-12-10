import { describe, expect, it } from "vitest";

import { defaultSettings, signalingRows, type SettingsState } from "./models";

const info = { operator: "o", country: "DE", privacyPolicy: "p", imprint: "i" };

function settings(patch: Partial<SettingsState>): SettingsState {
  return { ...defaultSettings(), projectHost: "gs.mydata.rocks", projectServer: info, ...patch };
}

describe("signalingRows", () => {
  it("shows the project server when the list is empty and the build enables it", () => {
    const rows = signalingRows(settings({}));
    expect(rows).toHaveLength(1);
    expect(rows[0]).toMatchObject({ host: "gs.mydata.rocks", isProjectServer: true });
  });

  it("shows nothing when only the local network or an own server is wanted", () => {
    expect(signalingRows(settings({ onlyLocal: true }))).toEqual([]);
  });

  it("shows nothing for a build without the project server", () => {
    expect(signalingRows(settings({ projectServer: null }))).toEqual([]);
  });

  it("shows only the own servers once one is added", () => {
    const rows = signalingRows(settings({ signalingUrls: ["wss://relay.example.test/s"] }));
    expect(rows.map((r) => [r.host, r.isProjectServer])).toEqual([["relay.example.test", false]]);
  });
});
