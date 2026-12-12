import type { CoreApi, InviteMailbox } from "@guardedsleep/core-wasm";
import type { SettingsState } from "../contract";

/** What the policy reads from the page: settings, the build's project server, the core. */
export interface PairingMailboxesHost {
  settings: () => SettingsState;
  projectServer: { enabled: boolean; host: string; mailboxUrl: string } | undefined;
  defaultMailboxUrls: () => string[];
  core: Pick<CoreApi, "filterOnlyLocal">;
  /** The other device named the project server and this one will not use it (parent only). */
  droppedProjectServer: () => void;
}

/** Which mailboxes a pairing uses; the one place where "Only same Wi-Fi or my own server" counts. */
export class PairingMailboxes {
  constructor(private readonly host: PairingMailboxesHost) {}

  /**
   * The mailboxes of a NEW pairing (baby only): the advanced list when set, else the project server
   * when the build offers it and "Only same Wi-Fi or my own server" is off, else the deployment's
   * own `/signaling`. Existing records never consult this.
   */
  newPairingUrls(): string[] {
    const s = this.host.settings();
    if (s.signalingUrls.length > 0) return s.signalingUrls;
    const project = this.host.projectServer;
    if (project?.enabled && !s.onlyLocal) return [project.mailboxUrl];
    return this.host.defaultMailboxUrls();
  }

  /**
   * The ONE place where "Only same Wi-Fi or my own server" (`SettingsState.onlyLocal`) filters the
   * project server out of a mailbox set (a new invite, an invite received here); the core owns the
   * rule. Without a project server (a build or test that has none) there is nothing to drop.
   */
  withOnlyLocal(mailboxes: InviteMailbox[]): InviteMailbox[] {
    const project = this.host.projectServer;
    if (!this.host.settings().onlyLocal || !project) return mailboxes;
    const kept = this.host.core.filterOnlyLocal(mailboxes, project.host);
    if (kept.length < mailboxes.length) this.host.droppedProjectServer();
    return kept;
  }
}
