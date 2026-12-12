import { webcrypto } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
  generateRememberKey,
  isDefiniteFailure,
  openRecord,
  sealRecord,
  type SealedRecord,
} from "./sealed-record";

const subtle = webcrypto.subtle as SubtleCrypto;
const RECORD = {
  role: "parent" as const,
  pskB64Url: "A".repeat(43),
  urls: ["wss://relay.test/sig"],
  pairedBefore: true,
  parentSecret: null,
  pinUntilS: null,
  name: "Nursery",
  lastUsedDay: 20_000,
};

async function sealed(): Promise<{ key: CryptoKey; value: SealedRecord }> {
  const key = await generateRememberKey(subtle);
  return { key, value: await sealRecord(subtle, key, "pairing", RECORD) };
}

async function failureOf(run: () => Promise<unknown>): Promise<unknown> {
  try {
    await run();
  } catch (error) {
    return error;
  }
  throw new Error("expected a failure");
}

/**
 * The classification of design D16 and D29: only a record that is definitely unreadable (bad tag,
 * unknown version, malformed field) deletes the store; a transient storage or crypto error keeps it.
 */
describe("sealed record failures", () => {
  // spec: web-client/unreadable-store-failure
  it("a tampered record, another key, an unknown version and a malformed field are definite", async () => {
    const { key, value } = await sealed();
    const bytes = new Uint8Array(value.ct);
    bytes[0] = (bytes[0] ?? 0) ^ 1;
    const tampered = { ...value, ct: bytes.buffer };
    const other = await generateRememberKey(subtle);
    const cases = [
      () => openRecord(subtle, key, tampered),
      () => openRecord(subtle, other, value),
      () => openRecord(subtle, key, { ...value, v: 2 }),
      () => openRecord(subtle, key, { ...value, iv: new Uint8Array(3) }),
      () => openRecord(subtle, key, "not a record"),
    ];
    for (const run of cases) {
      expect(isDefiniteFailure(await failureOf(run))).toBe(true);
    }
  });

  // spec: web-client/transient-read-error-keeps-the-data-failure
  it.each(["UnknownError", "QuotaExceededError", "AbortError", "InvalidStateError"])(
    "a %s from the storage or crypto layer is not definite",
    async (name) => {
      const { key, value } = await sealed();
      const failing = {
        decrypt: () => Promise.reject(new DOMException("transient", name)),
      } as unknown as SubtleCrypto;
      const error = await failureOf(() => openRecord(failing, key, value));
      expect(isDefiniteFailure(error)).toBe(false);
      expect(isDefiniteFailure(new DOMException("x", name))).toBe(false);
    },
  );
});
