import type { AppState, ConnectionUi, Role } from "../contract";
import { recordFromStored } from "./remember-keeper";
import type { RememberedRecord } from "./remember-store";
import type { StoredPairing } from "./run-state";

/** The one connection the web client shows (it keeps one in-memory pairing). */
export const WEB_CONNECTION_ID = "web";

/** Today as a local epoch day (days since 1970-01-01 on the wall clock, as Android's LocalDate). */
export function localEpochDay(): number {
  const now = new Date();
  return Math.floor(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 86_400_000);
}

type ConnectionFields = Pick<
  AppState,
  "connections" | "parentConnections" | "babyConnections" | "todayEpochDay"
>;

/**
 * What the page knows about its one pairing beside the secrets the pairing keeper holds: the role
 * it was made for and the day it was last used. Memory only, like the pairing; the row the
 * screens show and the record "Remember this browser" writes both come from here.
 */
export class PairedConnection {
  role: Role | null = null;
  lastUsedDay: number | null = null;

  /** A pairing made before (remembered): it keeps its own role and last use. */
  restore(role: Role, lastUsedDay: number | null): void {
    this.role = role;
    this.lastUsedDay = lastUsedDay;
  }

  /** A pairing made now for the role the page is in, used today. */
  begin(appRole: Role | null): void {
    this.role = appRole;
    this.touch();
  }

  touch(): void {
    this.lastUsedDay = localEpochDay();
  }

  isThe(app: AppState, role: Role, id: string): boolean {
    return app.paired && id === WEB_CONNECTION_ID && role === this.role;
  }

  /** Whether the paired role differs from `role` (a role change forgets the other one, D22). */
  isForOtherRole(app: AppState, role: Role): boolean {
    return app.paired && this.role !== role;
  }

  /** The pairing as remembered, or null while there is none. */
  record(stored: StoredPairing | null, app: AppState): RememberedRecord | null {
    const hasPairing = stored !== null && app.paired;
    if (!hasPairing || this.role === null) return null;
    return recordFromStored(stored, {
      role: this.role,
      name: app.peerName,
      lastUsedDay: this.lastUsedDay,
    });
  }

  /**
   * What the connection row reads: the one in-memory pairing for its role, and today's date taken
   * afresh on every change so "Used today" is right when the page stays open past midnight.
   */
  rows(app: AppState): ConnectionFields {
    const role = app.paired ? this.role : null;
    const one: ConnectionUi[] =
      role === null
        ? []
        : [
            {
              id: WEB_CONNECTION_ID,
              name: app.peerName,
              isDefault: false,
              selected: true,
              lastUsedDay: this.lastUsedDay,
              connected: false,
              manager: false,
            },
          ];
    return {
      connections: role === app.role ? one : [],
      parentConnections: role === "parent" ? one : [],
      babyConnections: role === "baby" ? one : [],
      todayEpochDay: localEpochDay(),
    };
  }
}
