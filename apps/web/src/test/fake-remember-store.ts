/**
 * An in-memory `RememberStore` for controller tests (`remember-this-browser`, design D18). It
 * records every call, so a test sees what the controller asked of the browser's storage. The
 * port beyond `probe` and `exists`:
 *
 * - `acquire()` takes the page's Web Lock (D14, D24) and says whether this page holds it;
 * - `load()` returns the remembered pairing, or null;
 * - `save(record)` writes it, creating the store on the first write;
 * - `requestPersistence()` asks the browser once for persistent storage, true when granted;
 * - `remove()` deletes the whole store (one delete path, D30).
 */

export interface RememberedRecord {
  /** The role the pairing was made for. */
  role: "parent" | "baby";
  pskB64Url: string;
  urls: string[];
  pairedBefore: boolean;
  parentSecret: string | null;
  pinUntilS: number | null;
  name: string | null;
  lastUsedDay: number | null;
}

export class FakeRememberStore {
  readonly calls: string[] = [];
  readonly saved: RememberedRecord[] = [];
  /** What the store holds; a test may seed it. */
  record: RememberedRecord | null = null;
  persistenceGranted = true;

  constructor(
    private readonly availability: "available" | "unavailable" = "available",
    private readonly lock: "held" | "other_tab" = "held",
  ) {}

  probe(): Promise<"available" | "unavailable"> {
    this.calls.push("probe");
    return Promise.resolve(this.availability);
  }
  exists(): Promise<boolean> {
    this.calls.push("exists");
    return Promise.resolve(this.record !== null);
  }
  acquire(): Promise<"held" | "other_tab"> {
    this.calls.push("acquire");
    return Promise.resolve(this.lock);
  }
  load(): Promise<RememberedRecord | null> {
    this.calls.push("load");
    return Promise.resolve(this.record);
  }
  save(record: RememberedRecord): Promise<void> {
    this.calls.push("save");
    this.saved.push(record);
    this.record = record;
    return Promise.resolve();
  }
  requestPersistence(): Promise<boolean> {
    this.calls.push("persist");
    return Promise.resolve(this.persistenceGranted);
  }
  remove(): Promise<void> {
    this.calls.push("remove");
    this.record = null;
    return Promise.resolve();
  }
}
