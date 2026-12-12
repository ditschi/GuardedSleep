import type { RememberedRecord } from "./remember-store";

/**
 * The sealed pairing of "Remember this browser" (`remember-this-browser`, design D3, D11): one
 * AES-256-GCM record `{id, v, iv, ct}` under a non-extractable key. The record id is bound as
 * additional authenticated data, so a record moved to another id fails like a bad tag. Pure
 * WebCrypto, no I/O: the IndexedDB adapter stores what this seals.
 */

const VERSION = 1;
const IV_BYTES = 12;
const AAD_PREFIX = "guardedsleep remembered pairing v1|";

/** The stored bytes are not a record of ours (format, version, IV, fields): never worth keeping. */
export class SealedRecordError extends Error {
  constructor() {
    super("sealed record");
    this.name = "SealedRecordError";
  }
}

/**
 * True only for failures that prove the store is unreadable for good (D16, D29): a format error
 * or a failed tag check (`OperationError`). Anything else (disk, quota, abort) may pass, so the
 * data stays.
 */
export function isDefiniteFailure(error: unknown): boolean {
  if (error instanceof SealedRecordError) return true;
  // By name, not instanceof: the exception may come from another realm (iframe, node:crypto).
  return error instanceof Error && error.name === "OperationError";
}

export interface SealedRecord {
  id: string;
  v: typeof VERSION;
  /** A fresh random 96-bit IV for every seal. */
  iv: Uint8Array<ArrayBuffer>;
  ct: ArrayBuffer;
}

const aad = (id: string): Uint8Array<ArrayBuffer> => new TextEncoder().encode(AAD_PREFIX + id);

/** A fresh key that nobody, this page included, can read out (`extractable: false`). */
export function generateRememberKey(subtle: SubtleCrypto): Promise<CryptoKey> {
  return subtle.generateKey({ name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
}

export async function sealRecord(
  subtle: SubtleCrypto,
  key: CryptoKey,
  id: string,
  record: RememberedRecord,
): Promise<SealedRecord> {
  const iv = globalThis.crypto.getRandomValues(new Uint8Array(IV_BYTES));
  const plain = new TextEncoder().encode(JSON.stringify(record));
  const ct = await subtle.encrypt({ name: "AES-GCM", iv, additionalData: aad(id) }, key, plain);
  return { id, v: VERSION, iv, ct };
}

function isBytes(value: unknown): value is ArrayBuffer | ArrayBufferView<ArrayBuffer> {
  return (
    ArrayBuffer.isView(value) || Object.prototype.toString.call(value) === "[object ArrayBuffer]"
  );
}

function isRole(value: unknown): value is RememberedRecord["role"] {
  return value === "parent" || value === "baby";
}

const orNull = (value: unknown, type: "string" | "number"): boolean =>
  value === null || typeof value === type;

/** Field-by-field: anything else than the exact shape is as bad as a wrong tag. */
function parseRecord(value: unknown): RememberedRecord {
  if (typeof value !== "object" || value === null) throw new SealedRecordError();
  const r = value as Record<string, unknown>;
  const valid =
    isRole(r["role"]) &&
    typeof r["pskB64Url"] === "string" &&
    Array.isArray(r["urls"]) &&
    r["urls"].every((u) => typeof u === "string") &&
    typeof r["pairedBefore"] === "boolean" &&
    orNull(r["parentSecret"], "string") &&
    orNull(r["pinUntilS"], "number") &&
    orNull(r["name"], "string") &&
    orNull(r["lastUsedDay"], "number");
  if (!valid) throw new SealedRecordError();
  return {
    role: r["role"] as RememberedRecord["role"],
    pskB64Url: r["pskB64Url"] as string,
    urls: r["urls"] as string[],
    pairedBefore: r["pairedBefore"] as boolean,
    parentSecret: r["parentSecret"] as string | null,
    pinUntilS: r["pinUntilS"] as number | null,
    name: r["name"] as string | null,
    lastUsedDay: r["lastUsedDay"] as number | null,
  };
}

/** Opens a stored record; rejects on a bad tag, key, id, version, IV or field. */
export async function openRecord(
  subtle: SubtleCrypto,
  key: CryptoKey,
  value: unknown,
): Promise<RememberedRecord> {
  if (typeof value !== "object" || value === null) throw new SealedRecordError();
  const { id, v, iv, ct } = value as Record<string, unknown>;
  if (typeof id !== "string" || v !== VERSION || !isBytes(iv) || !isBytes(ct)) {
    throw new SealedRecordError();
  }
  if (iv.byteLength !== IV_BYTES) throw new SealedRecordError();
  const plain = await subtle.decrypt({ name: "AES-GCM", iv, additionalData: aad(id) }, key, ct);
  try {
    return parseRecord(JSON.parse(new TextDecoder().decode(plain)));
  } catch {
    throw new SealedRecordError();
  }
}
