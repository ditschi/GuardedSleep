import type { LinkDriver } from "./link-driver";
import type { Run } from "./run-state";
import type { MicrophonePermission } from "./talk-audio";
import type { ParentTalkModel } from "./talk-model";

/** The browser's microphone for talk-back (parent): the support check, the permission, the prompt. */
export interface TalkMicPort {
  /** False in iOS Safari and on a page without media devices: the button says "not supported". */
  supported: boolean;
  query(): Promise<MicrophonePermission>;
  /** The permission step: asks once and closes the microphone again at once. */
  request(): Promise<"granted" | "refused">;
}

/** What the talk controls need from the controller that owns them. */
export interface ParentTalkHost {
  readonly model: ParentTalkModel;
  /** Absent: talk-back is "not supported" here. */
  readonly mic: TalkMicPort | undefined;
  currentRun(): Run | null;
}

/** The parent's push-to-talk intents and the microphone permission step before the first talk. */
export class ParentTalkControls {
  constructor(private readonly host: ParentTalkHost) {}

  setTalk(pressed: boolean): void {
    if (pressed) this.pressed();
    else this.released();
  }

  /** The page left the front: the talk ends at once. */
  interrupt(): void {
    this.released();
  }

  requestPermission(): void {
    const port = this.host.mic;
    if (!port) return;
    void port.request().then((result) => this.permissionResult(result === "granted"));
  }

  permissionResult(granted: boolean): void {
    this.host.model.setPermission(granted ? "done" : "refused");
  }

  dismissPermission(): void {
    const permission = this.host.model.permission;
    this.host.model.setPermission(permission === "done" ? "granted" : "unknown");
  }

  /** An alert is about to sound on this device: a talk in progress ends first. */
  preempt(): void {
    if (this.host.model.busy) {
      this.host.currentRun()?.driver?.input({ type: "alert_preempts_talk" });
    }
  }

  /** Asks the browser again whether the microphone is allowed (after a failed microphone). */
  refreshPermission(run: Run): void {
    const port = this.host.mic;
    if (!port?.supported) return;
    void port.query().then((state) => {
      if (this.host.currentRun() === run && state === "granted") {
        this.host.model.setPermission("granted");
      }
    });
  }

  /** The driver of the current run when this device is the parent. */
  private parentDriver(): LinkDriver | null {
    const run = this.host.currentRun();
    return run?.role === "parent" ? (run.driver ?? null) : null;
  }

  /** No talk is running and the button is enabled. */
  private canStart(): boolean {
    return !this.host.model.busy && this.host.model.available;
  }

  private pressed(): void {
    const driver = this.parentDriver();
    const model = this.host.model;
    if (!driver || !this.canStart()) return;
    if (model.permission !== "granted" && model.permission !== "done") {
      // The permission step comes before the first talk, never during a hold: nothing is sent.
      model.setPermission("sheet");
      return;
    }
    // Warm start: the browser opens the microphone now; it is attached only at the grant.
    driver.media((m) => void m.warmTalkMic());
    driver.input({ type: "set_talk", pressed: true });
  }

  private released(): void {
    const driver = this.parentDriver();
    if (!driver || !this.host.model.busy) return;
    driver.input({ type: "set_talk", pressed: false });
    // Released before the grant: the warm microphone was never attached; close it now.
    driver.media((m) => m.discardTalkMic());
  }
}
