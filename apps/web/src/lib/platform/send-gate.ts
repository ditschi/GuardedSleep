import type { LinkInput } from "@guardedsleep/core-wasm";
import type { Cancel, Timers } from "./clock";
import type { OutboundAudioStats } from "./media-engine";
import { QUIET_SEND_CHECK_MS, RESUME_CHECK_MS } from "./policy";

/** The sender side of the live attempt that the gate drives. */
export interface SendPort {
  setSendAttached(attached: boolean): Promise<boolean>;
  outboundAudioStats(): Promise<OutboundAudioStats | null>;
}

export interface SendGateOptions {
  /** Silences or opens the microphone graph at once (`track.enabled`, gain). */
  setMicEnabled(enabled: boolean): void;
  livePort(): SendPort | null;
  timers: Timers;
  dispatch(input: LinkInput): void;
}

/**
 * Baby: the quiet link. A closed microphone is taken off the RTP sender (`replaceTrack(null)`), so
 * no packet leaves; an open one is put back. All sender changes run through one promise queue, so
 * quick toggles never overlap. The gate only measures: after a mute it reports a sender that
 * still sends (`quiet_send_leak`), after a resume one that does not (`audio_resume_failed`); the
 * core decides what that means.
 */
export class SendGate {
  /** The microphone is closed until the core opens it. */
  private wanted: boolean | null = false;
  private chain: Promise<void> = Promise.resolve();
  private check: Cancel | null = null;

  constructor(private readonly o: SendGateOptions) {}

  /** The core opened (true) or closed (false) the microphone. */
  set(open: boolean): void {
    this.wanted = open;
    this.cancelCheck();
    this.o.setMicEnabled(open);
    this.enqueue(open);
  }

  /** A new attempt became live: bring its sender into the wanted state. */
  reapply(): void {
    if (this.wanted !== null) this.enqueue(this.wanted);
  }

  cancel(): void {
    this.wanted = null;
    this.cancelCheck();
  }

  private enqueue(open: boolean): void {
    this.chain = this.chain.then(() => this.apply(open)).catch(() => undefined);
  }

  private async apply(open: boolean): Promise<void> {
    const port = this.o.livePort();
    if (!port) return;
    await port.setSendAttached(open);
    if (this.wanted !== open) return;
    const base = await port.outboundAudioStats();
    if (this.wanted !== open || base === null) return;
    this.cancelCheck();
    this.check = open
      ? this.o.timers.after(() => void this.resumeCheck(port, base), RESUME_CHECK_MS)
      : this.o.timers.after(() => void this.quietCheck(port, base), QUIET_SEND_CHECK_MS);
  }

  private async quietCheck(port: SendPort, base: OutboundAudioStats): Promise<void> {
    const now = await port.outboundAudioStats().catch(() => null);
    if (now === null || this.wanted !== false) return;
    if (now.packetsSent <= base.packetsSent) return;
    // At least 1, like Android: packets did leave, and 0 would read as no leak.
    const kbps = Math.max(
      1,
      Math.round(((now.bytesSent - base.bytesSent) * 8) / QUIET_SEND_CHECK_MS),
    );
    this.o.dispatch({ type: "quiet_send_leak", kbps });
  }

  private async resumeCheck(port: SendPort, base: OutboundAudioStats): Promise<void> {
    const now = await port.outboundAudioStats().catch(() => null);
    if (now === null || this.wanted !== true) return;
    if (now.packetsSent > base.packetsSent) return;
    this.o.dispatch({ type: "audio_resume_failed" });
  }

  private cancelCheck(): void {
    this.check?.();
    this.check = null;
  }
}
