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
export function isDefiniteFailure<E>(error: E): boolean {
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

type Bytes = ArrayBuffer | ArrayBufferView<ArrayBuffer>;

const isBytes = <T>(value: T): value is T & Bytes =>
  ArrayBuffer.isView(value) || Object.prototype.toString.call(value) === "[object ArrayBuffer]";

type Field = keyof RememberedRecord;

/** A decoded object whose fields are not yet trusted. */
type UntrustedFields = { readonly [F in Field]?: unknown };

/** Typed reads of one decoded object: any other shape than the exact one is as bad as a bad tag. */
class FieldReader {
  private readonly fields: UntrustedFields;

  constructor(value: unknown) {
    if (typeof value !== "object" || value === null) throw new SealedRecordError();
    this.fields = value as UntrustedFields;
  }

  private raw<T>(field: Field, accepts: (value: unknown) => value is T): T {
    const value = this.fields[field];
    if (!accepts(value)) throw new SealedRecordError();
    return value;
  }

  role(field: Field): RememberedRecord["role"] {
    return this.raw(field, (v): v is RememberedRecord["role"] => v === "parent" || v === "baby");
  }

  str(field: Field): string {
    return this.raw(field, (v): v is string => typeof v === "string");
  }

  bool(field: Field): boolean {
    return this.raw(field, (v): v is boolean => typeof v === "boolean");
  }

  strArray(field: Field): string[] {
    return this.raw(
      field,
      (v): v is string[] => Array.isArray(v) && v.every((item) => typeof item === "string"),
    );
  }

  strOrNull(field: Field): string | null {
    return this.raw(field, (v): v is string | null => v === null || typeof v === "string");
  }

  numOrNull(field: Field): number | null {
    return this.raw(field, (v): v is number | null => v === null || typeof v === "number");
  }

  /** Field by field: the exact shape of a remembered record, nothing else. */
  record(): RememberedRecord {
    return {
      role: this.role("role"),
      pskB64Url: this.str("pskB64Url"),
      urls: this.strArray("urls"),
      pairedBefore: this.bool("pairedBefore"),
      parentSecret: this.strOrNull("parentSecret"),
      pinUntilS: this.numOrNull("pinUntilS"),
      name: this.strOrNull("name"),
      lastUsedDay: this.numOrNull("lastUsedDay"),
    };
  }
}

/** The envelope as stored: anything but `{id, v: 1, iv (12 bytes), ct}` is not ours. */
function readEnvelope(value: unknown): {
  id: string;
  iv: ArrayBuffer | ArrayBufferView<ArrayBuffer>;
  ct: ArrayBuffer | ArrayBufferView<ArrayBuffer>;
} {
  if (typeof value !== "object" || value === null) throw new SealedRecordError();
  const { id, v, iv, ct } = value as Record<string, unknown>;
  const wellFormed = typeof id === "string" && v === VERSION && isBytes(iv) && isBytes(ct);
  if (!wellFormed || iv.byteLength !== IV_BYTES) throw new SealedRecordError();
  return { id, iv, ct };
}

/** Opens a stored record; rejects on a bad tag, key, id, version, IV or field. */
export async function openRecord(
  subtle: SubtleCrypto,
  key: CryptoKey,
  value: unknown,
): Promise<RememberedRecord> {
  const { id, iv, ct } = readEnvelope(value);
  const plain = await subtle.decrypt({ name: "AES-GCM", iv, additionalData: aad(id) }, key, ct);
  try {
    return new FieldReader(JSON.parse(new TextDecoder().decode(plain))).record();
  } catch {
    throw new SealedRecordError();
  }
}
