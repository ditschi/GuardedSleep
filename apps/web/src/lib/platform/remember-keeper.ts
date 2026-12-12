import type { AppState, RememberBrowser } from "../contract";
import type { RememberedRecord, RememberStore } from "./remember-store";
import type { StoredPairing } from "./run-state";

/** What the keeper needs from the controller that owns it. */
export interface RememberHost {
  readonly switchState: () => RememberBrowser;
  readonly setSwitchState: (state: RememberBrowser) => void;
  /** The pairing as it stands now (its own role, name and last use), or null while there is none. */
  readonly currentRecord: () => RememberedRecord | null;
  /** Shows a remembered pairing as the one connection row; nothing starts (design D12). */
  readonly showRestored: (record: RememberedRecord) => void;
}

/** The part of a remembered record that lives on in the pairing keeper. */
export function storedFromRecord(record: RememberedRecord): StoredPairing {
  return {
    pskB64Url: record.pskB64Url,
    urls: record.urls,
    pairedBefore: record.pairedBefore,
    parentSecret: record.parentSecret,
    pinUntilS: record.pinUntilS,
  };
}

/** What the page knows about the pairing beside the kept secrets. */
export interface PairingFacts {
  role: RememberedRecord["role"];
  name: string | null;
  lastUsedDay: number | null;
}

export function recordFromStored(stored: StoredPairing, facts: PairingFacts): RememberedRecord {
  return { ...stored, ...facts };
}

/** A change of the pairing, its peer's name or the start of monitoring is worth writing through. */
export function changesRemembered(patch: Partial<AppState>, becamePaired: boolean): boolean {
  const namesPeer = "peerName" in patch;
  const startsMonitoring = patch.monitoring === true;
  return becamePaired || namesPeer || startsMonitoring;
}

/**
 * "Remember this browser": restores the pairing at start, writes it through while the switch is on
 * and deletes it on every way out. The switch is on exactly when the store exists (design D13);
 * only the page that holds the Web Lock restores and writes (D14); a transient failure keeps the
 * data and makes the switch unavailable for this page (D29); one delete path (D30).
 */
export class RememberKeeper {
  /** This page holds the Web Lock, so it alone may restore and write the remembered pairing. */
  private lock = false;
  private restoring = false;

  constructor(
    private readonly store: RememberStore | undefined,
    private readonly host: RememberHost,
  ) {}

  /** Reads the store once at start; settles when the remembered pairing, if any, is back. */
  async restore(): Promise<void> {
    const store = this.store;
    if (!store) return;
    try {
      if ((await store.probe()) === "unavailable") return this.host.setSwitchState("unavailable");
      if (!(await store.exists())) return this.host.setSwitchState("off");
      if ((await store.acquire()) === "other_tab") return this.host.setSwitchState("other_tab");
      this.lock = true;
      const record = await store.load();
      if (record) this.show(record);
      // On exactly while the store exists (D13); a record that could not be opened deleted it.
      this.host.setSwitchState((await store.exists()) ? "on" : "off");
    } catch {
      this.failed();
    }
  }

  setSwitch(on: boolean): void {
    void (on ? this.turnOn() : this.turnOff());
  }

  /** Writes the pairing when the switch is on and this page holds the lock. */
  persist(): void {
    const record = this.host.currentRecord();
    if (record) this.write(record);
  }

  private write(record: RememberedRecord): void {
    if (this.store && this.mayWrite()) this.store.save(record).catch(() => this.failed());
  }

  /** The pairing was forgotten; the switch stays on and the next pairing re-creates the store. */
  forgotten(): void {
    if (this.host.switchState() !== "on") return;
    this.remove().catch(() => this.failed());
  }

  private show(record: RememberedRecord): void {
    this.restoring = true;
    this.host.showRestored(record);
    this.restoring = false;
  }

  private mayWrite(): boolean {
    return !this.restoring && this.host.switchState() === "on" && this.lock;
  }

  private async turnOn(): Promise<void> {
    const store = this.store;
    if (!store || this.host.switchState() !== "off") return;
    try {
      if (!this.lock) {
        if ((await store.acquire()) === "other_tab") return this.host.setSwitchState("other_tab");
        this.lock = true;
      }
      await store.create();
      this.host.setSwitchState("on");
      this.persist();
      // Ask once; a refusal changes nothing (D6).
      void store.requestPersistence();
    } catch {
      this.failed();
    }
  }

  private async turnOff(): Promise<void> {
    if (!this.store || this.host.switchState() !== "on") return;
    try {
      await this.remove();
      this.host.setSwitchState("off");
    } catch {
      this.failed();
    }
  }

  private remove(): Promise<void> {
    return this.store?.remove() ?? Promise.resolve();
  }

  private failed(): void {
    this.host.setSwitchState("unavailable");
  }
}
