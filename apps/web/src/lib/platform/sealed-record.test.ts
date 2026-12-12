import { webcrypto } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { RememberedRecord } from "../../test/fake-remember-store";
import { generateRememberKey, openRecord, sealRecord } from "./sealed-record";

/**
 * The sealed record of "Remember this browser" (`remember-this-browser`, design D3, D11): the
 * pairing as AES-256-GCM ciphertext under a non-extractable key, the record id bound as AAD.
 * Node's WebCrypto stands in for the browser's.
 */

const subtle = webcrypto.subtle as unknown as SubtleCrypto;

const PAIRING: RememberedRecord = {
  role: "parent",
  pskB64Url: "A".repeat(43),
  urls: ["wss://relay.test/sig"],
  pairedBefore: true,
  parentSecret: "ab".repeat(32),
  pinUntilS: 1_900_000_000,
  name: "Nursery",
  lastUsedDay: 20_000,
};

async function sealed() {
  const key = await generateRememberKey(subtle);
  return { key, record: await sealRecord(subtle, key, "pairing", PAIRING) };
}

describe("sealed record", () => {
  // spec: web-client/only-ciphertext-in-the-database-failure-guard
  it("round-trips the pairing and has the shape {id, v, iv, ct}", async () => {
    const { key, record } = await sealed();
    expect(Object.keys(record).sort()).toEqual(["ct", "id", "iv", "v"]);
    expect(record.id).toBe("pairing");
    expect(record.v).toBe(1);
    expect(new Uint8Array(record.iv)).toHaveLength(12);
    expect(await openRecord(subtle, key, record)).toEqual(PAIRING);
  });

  it("the key is non-extractable", async () => {
    const key = await generateRememberKey(subtle);
    expect(key.extractable).toBe(false);
    expect(key.algorithm).toMatchObject({ name: "AES-GCM", length: 256 });
    await expect(subtle.exportKey("raw", key)).rejects.toThrow();
  });

  it("ten seals use ten different 96-bit IVs", async () => {
    const key = await generateRememberKey(subtle);
    const ivs = new Set<string>();
    for (let i = 0; i < 10; i++) {
      const record = await sealRecord(subtle, key, "pairing", PAIRING);
      ivs.add(Buffer.from(record.iv).toString("hex"));
    }
    expect(ivs.size).toBe(10);
  });

  it("the ciphertext holds no readable pairing material", async () => {
    const { record } = await sealed();
    const text = Buffer.from(record.ct).toString("latin1");
    expect(text.includes("Nursery")).toBe(false);
    expect(text.includes(PAIRING.pskB64Url)).toBe(false);
  });

  it("fails on a changed byte, another key, another id, another version", async () => {
    const { key, record } = await sealed();
    const flipped = new Uint8Array(record.ct);
    flipped[0] = (flipped[0] ?? 0) ^ 1;
    await expect(openRecord(subtle, key, { ...record, ct: flipped.buffer })).rejects.toThrow();
    const other = await generateRememberKey(subtle);
    await expect(openRecord(subtle, other, record)).rejects.toThrow();
    await expect(openRecord(subtle, key, { ...record, id: "other" })).rejects.toThrow();
    await expect(openRecord(subtle, key, { ...record, v: 2 })).rejects.toThrow();
  });

  it("a missing or malformed field fails like a bad tag", async () => {
    const { key, record } = await sealed();
    const broken: unknown[] = [
      null,
      "text",
      { ...record, iv: undefined },
      { ...record, ct: undefined },
      { ...record, iv: new Uint8Array(8) },
      { ...record, v: "1" },
    ];
    for (const value of broken) {
      await expect(openRecord(subtle, key, value)).rejects.toThrow();
    }
  });
});
