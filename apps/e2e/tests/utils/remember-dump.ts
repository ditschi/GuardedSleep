import type { Page } from "@playwright/test";

/**
 * Reads the "Remember this browser" database as the test sees it (`remember-this-browser`, design
 * D26): every binary field is decoded as UTF-8 and latin1 and searched for the pairing's secrets in
 * base64url, standard base64, hex and raw bytes.
 */

export const REMEMBER_DB = "guardedsleep-remembered";

/** One database value with its binary fields as plain byte arrays, so it crosses the page border. */
export interface DumpedValue {
  [field: string]: unknown;
}

export interface RememberDump {
  /** Store name to its values. */
  stores: Record<string, DumpedValue[]>;
}

/** Runs in the page: the content of the remembered database; null when it does not exist. */
async function readInPage(name: string): Promise<RememberDump | null> {
  const known = (await indexedDB.databases?.()) ?? [];
  if (!known.some((info) => info.name === name)) return null;
  const promisify = <T>(request: IDBRequest<T>): Promise<T> =>
    new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
  const plain = (value: unknown): unknown => {
    if (value instanceof ArrayBuffer) return { bytes: Array.from(new Uint8Array(value)) };
    if (ArrayBuffer.isView(value)) {
      const view = new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
      return { bytes: Array.from(view) };
    }
    if (typeof CryptoKey !== "undefined" && value instanceof CryptoKey) {
      return { cryptoKey: { extractable: value.extractable } };
    }
    if (Array.isArray(value)) return value.map(plain);
    if (value && typeof value === "object") {
      return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, plain(v)]));
    }
    return value;
  };
  const db = await promisify(indexedDB.open(name));
  const stores: Record<string, DumpedValue[]> = {};
  for (const store of Array.from(db.objectStoreNames)) {
    const rows = await promisify(db.transaction(store).objectStore(store).getAll());
    stores[store] = rows.map((row) => plain(row) as DumpedValue);
  }
  db.close();
  return { stores };
}

export async function readRememberDb(page: Page): Promise<RememberDump | null> {
  return page.evaluate(readInPage, REMEMBER_DB);
}

const isObject = (value: unknown): value is object => typeof value === "object" && value !== null;

function bytesOf(value: unknown): number[] | null {
  const isBinary = isObject(value) && "bytes" in value;
  return isBinary ? (value as { bytes: number[] }).bytes : null;
}

/** Every binary field of the dump, as byte arrays. */
function binaries(value: unknown, into: number[][] = []): number[][] {
  const bytes = bytesOf(value);
  if (bytes) into.push(bytes);
  else if (Array.isArray(value)) value.forEach((v) => binaries(v, into));
  else if (value && typeof value === "object")
    Object.values(value).forEach((v) => binaries(v, into));
  return into;
}

/** The ways a secret could sit in the database: text, base64url, base64, hex, raw bytes. */
function spellings(secret: string | Uint8Array): string[] {
  const raw = typeof secret === "string" ? Buffer.from(secret, "utf8") : Buffer.from(secret);
  const text = typeof secret === "string" ? [secret] : [];
  return [
    ...text,
    raw.toString("base64url"),
    raw.toString("base64"),
    raw.toString("hex"),
    raw.toString("latin1"),
  ];
}

/**
 * The secrets (by label) that show up anywhere in the dump: in a plain field, or in a binary field
 * decoded as UTF-8 or latin1. Empty means only ciphertext is stored.
 */
export function findSecrets(
  dump: RememberDump,
  secrets: Record<string, string | Uint8Array>,
): string[] {
  const haystacks = [JSON.stringify(dump, (key, v) => (key === "bytes" ? undefined : v))];
  for (const bytes of binaries(dump)) {
    const buffer = Buffer.from(bytes);
    haystacks.push(buffer.toString("utf8"), buffer.toString("latin1"), buffer.toString("hex"));
  }
  return Object.entries(secrets)
    .filter(([, secret]) => spellings(secret).some((s) => haystacks.some((h) => h.includes(s))))
    .map(([label]) => label);
}

/** The records of the `pairings` store must be `{id, v, iv (12 bytes), ct}`, and `ct` not JSON. */
export function recordShapeProblems(dump: RememberDump): string[] {
  const rows = dump.stores["pairings"] ?? [];
  const problems: string[] = [];
  if (rows.length !== 1) problems.push(`expected one record, found ${rows.length}`);
  for (const row of rows) {
    if (Object.keys(row).sort().join() !== "ct,id,iv,v")
      problems.push("fields are not id, v, iv, ct");
    if (row["v"] !== 1) problems.push("v is not 1");
    if ((bytesOf(row["iv"]) ?? []).length !== 12) problems.push("iv is not 12 bytes");
    const ct = Buffer.from(bytesOf(row["ct"]) ?? []);
    try {
      JSON.parse(ct.toString("utf8"));
      problems.push("ct decodes to JSON");
    } catch {
      // Not JSON: as it should be.
    }
  }
  return problems;
}
