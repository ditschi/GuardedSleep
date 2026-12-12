import type { RememberedRecord } from "../lib/platform/remember-store";

/** An in-memory `RememberStore` for controller tests (design D18); `calls` records every call. */

export type { RememberedRecord };

export class FakeRememberStore {
  readonly calls: string[] = [];
  readonly saved: RememberedRecord[] = [];
  /** What the store holds; a test may seed it. */
  record: RememberedRecord | null = null;
  persistenceGranted = true;

  constructor(
    private readonly availability: "available" | "unavailable" = "available",
    /** What the next `acquire` answers; a test may change it. */
    public lock: "held" | "other_tab" = "held",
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
  release(): void {
    this.calls.push("release");
  }
  create(): Promise<void> {
    this.calls.push("create");
    return Promise.resolve();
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
