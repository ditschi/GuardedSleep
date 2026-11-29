import type { LinkInput } from "@guardedsleep/core-wasm";
import type { SignalingFactory, SignalingSocket } from "./signaling";

/** The longest mailbox frame passed on to the core (`signaling-mailboxes`: frames are capped at 64 KiB). */
const MAX_FRAME_CHARS = 64 * 1024;

/** What the sockets need from the driver that owns them. */
export interface MailboxHost {
  readonly signaling: SignalingFactory;
  /**
   * Whether the page may open this mailbox address (the deployment CSP and the off switch,
   * `mailbox-policy.ts`). A refused address is reported to the core as closed, never opened.
   */
  readonly allowed: ((url: string) => boolean) | undefined;
  dispatch(input: LinkInput): void;
  /** Runs `fn` on the next timer turn (never inside the core's own callback). */
  later(fn: () => void): void;
}

interface OpenSocket {
  gen: number;
  socket: SignalingSocket;
}

/** One socket per mailbox id, opened and closed only on the core's actions. */
export class MailboxSockets {
  private readonly sockets = new Map<number, OpenSocket>();
  private generation = 0;

  constructor(private readonly host: MailboxHost) {}

  /**
   * Opens exactly the address the core named for mailbox `id`. A failed open comes back as
   * `mailbox_closed`, never as a retry.
   */
  open(id: number, url: string): void {
    this.close(id);
    if (this.host.allowed && !this.host.allowed(url)) {
      // The core backs off and tries its other mailboxes; nothing leaves the page for this host.
      this.host.later(() => this.host.dispatch({ type: "mailbox_closed", id, reason: "blocked" }));
      return;
    }
    const gen = ++this.generation;
    // Callbacks of a replaced socket are dropped; the core only hears about the current one.
    const current = (): boolean => this.sockets.get(id)?.gen === gen;
    const socket = this.host.signaling(url, {
      onOpen: () => {
        if (current()) this.host.dispatch({ type: "mailbox_opened", id });
      },
      onMessage: (bytes) => {
        // A frame over the cap is dropped here (a relay is untrusted); the core caps too.
        if (current() && bytes.length <= MAX_FRAME_CHARS) {
          this.host.dispatch({ type: "mailbox_frame", id, bytes });
        }
      },
      onClose: () => {
        if (current()) this.host.dispatch({ type: "mailbox_closed", id, reason: "closed" });
      },
    });
    this.sockets.set(id, { gen, socket });
  }

  close(id: number): void {
    this.sockets.get(id)?.socket.close();
    this.sockets.delete(id);
  }

  send(id: number, frame: string): void {
    this.sockets.get(id)?.socket.send(frame);
  }

  closeAll(): void {
    for (const { socket } of this.sockets.values()) socket.close();
    this.sockets.clear();
  }
}
