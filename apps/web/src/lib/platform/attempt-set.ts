import type { LinkAction, LinkInput } from "@guardedsleep/core-wasm";
import type { ConnectionPath } from "../contract";
import { FLUSH_MS } from "./policy";
import type { AttemptPort, MediaEngine } from "./media-engine";

type ActionOf<K extends LinkAction["type"]> = Extract<LinkAction, { type: K }>;

/** The attempt that has the talk microphone; `isCurrent` turns false when it moved on. */
export interface TalkMicRef {
  port: AttemptPort;
  isCurrent(): boolean;
}

/** What the attempts need from the driver that owns them. */
export interface AttemptHost {
  readonly media: MediaEngine;
  dispatch(input: LinkInput): void;
  /** Runs `fn` after `ms` (cancelled with the driver). */
  after(fn: () => void, ms: number): void;
  /** A stop was announced: a close waits for the notice to leave. */
  isClosing(): boolean;
  isTornDown(): boolean;
  /** A new attempt became the live one. */
  onLive(): void;
  /** The selected candidate pair of an attempt is known. */
  onConnectionPath?(path: ConnectionPath | null): void;
}

/** The core's attempts by handle: created and closed only on its actions. */
export class AttemptSet {
  private readonly ports = new Map<number, AttemptPort>();
  /** The newest attempt that was not closed: stats and RTP checks look at this one. */
  live: number | null = null;
  /** Parent: the attempt whose talk sender has (or is getting) the microphone. */
  talkMicAttempt: number | null = null;

  constructor(private readonly host: AttemptHost) {}

  get(handle: number): AttemptPort | undefined {
    return this.ports.get(handle);
  }

  /** The live attempt with its handle, or null when there is none. */
  livePort(): { handle: number; port: AttemptPort } | null {
    const handle = this.live;
    const port = handle === null ? undefined : this.ports.get(handle);
    return handle !== null && port ? { handle, port } : null;
  }

  /** The attempt that has or gets the talk microphone, or null. */
  talkMic(): TalkMicRef | null {
    const handle = this.talkMicAttempt;
    const port = handle === null ? undefined : this.ports.get(handle);
    if (handle === null || !port) return null;
    return { port, isCurrent: () => this.talkMicAttempt === handle };
  }

  /**
   * Attaches or detaches the parent's microphone on the talk sender of `handle`; the core hears
   * the outcome as an input. A result that a later call overtook is dropped.
   */
  setTalkMic(action: ActionOf<"set_talk_mic">): void {
    const { attempt: handle, enabled } = action;
    const port = this.ports.get(handle);
    this.talkMicAttempt = enabled ? handle : null;
    if (!port) {
      // The attempt is already gone: nothing to attach to, and no microphone may stay open.
      this.host.media.discardTalkMic();
      if (enabled) this.host.after(() => this.host.dispatch({ type: "talk_mic_failed" }), 0);
      return;
    }
    this.host.media.setTalkMic(port, enabled).then(
      (result) => {
        if (this.host.isTornDown()) return;
        if (result === "attached") this.host.dispatch({ type: "talk_mic_attached" });
        else if (result === "failed") this.host.dispatch({ type: "talk_mic_failed" });
      },
      () => {
        if (!this.host.isTornDown() && enabled) this.host.dispatch({ type: "talk_mic_failed" });
      },
    );
  }

  create(action: ActionOf<"create_attempt">): void {
    const handle = action.attempt;
    try {
      const port = this.host.media.createAttempt(
        action.offerer,
        this.listenerFor(handle),
        action.ice_servers ?? [],
      );
      this.ports.set(handle, port);
      this.live = handle;
      this.host.onLive();
    } catch {
      // The core sees a failed attempt and schedules the next one.
      this.host.after(
        () => this.host.dispatch({ type: "attempt_pc_state", attempt: handle, state: "failed" }),
        0,
      );
    }
  }

  close(action: ActionOf<"close_attempt">): void {
    const handle = action.attempt;
    const port = this.ports.get(handle);
    if (!port) return;
    if (this.live === handle) this.live = null;
    if (!this.host.isClosing()) {
      this.ports.delete(handle);
      port.close();
      return;
    }
    // A stop notice was just written to the DataChannel; let it leave before the close.
    this.host.after(() => {
      this.ports.delete(handle);
      port.close();
    }, FLUSH_MS);
  }

  closeAll(): void {
    for (const port of this.ports.values()) {
      try {
        port.close();
      } catch {
        // Best effort: the peer connection is going away anyway.
      }
    }
    this.ports.clear();
  }

  private listenerFor(handle: number): Parameters<MediaEngine["createAttempt"]>[1] {
    // Reports of an attempt that was already closed are dropped.
    const known = (input: LinkInput): void => {
      if (this.ports.has(handle)) this.host.dispatch(input);
    };
    return {
      onLocalDescription: (sdp_type, sdp) =>
        known({ type: "attempt_local_description", attempt: handle, sdp_type, sdp }),
      onLocalIce: (candidate) => known({ type: "attempt_local_ice", attempt: handle, candidate }),
      onDataOpen: () => known({ type: "attempt_data_open", attempt: handle }),
      onDataMessage: (text) => known({ type: "attempt_data_message", attempt: handle, text }),
      onDataClosed: () => known({ type: "attempt_data_closed", attempt: handle }),
      onDtlsFingerprint: (fingerprint) =>
        known({ type: "attempt_dtls_fingerprint", attempt: handle, fingerprint }),
      onConnectionPath: (path) => {
        if (this.ports.has(handle)) this.host.onConnectionPath?.(path);
      },
      onConnectionState: (state) => known({ type: "attempt_pc_state", attempt: handle, state }),
    };
  }
}
