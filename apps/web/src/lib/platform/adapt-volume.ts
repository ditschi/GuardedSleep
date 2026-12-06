/*
 * The web parent's "Adapt start volume to surroundings" setting and its browser permission
 * (`web-client` "Web microphone permission is asked once, at the switch"). The permission is asked
 * here, when the parent turns the switch on, and nowhere else: the measurer only checks it, so an
 * alert never causes a prompt. A refusal is final: the switch stays off and the setting shows how
 * to allow it in the browser. Nothing here is stored; the browser keeps the grant and the page
 * learns it again from the permission state.
 */
import type { LinkDriver } from "./link-driver";
import type { TalkMicPort } from "./parent-talk";
import type { MicrophonePermission } from "./talk-audio";

export interface AdaptVolumeHost {
  /** Absent where the page has no microphone support: the switch cannot be turned on. */
  mic: TalkMicPort | undefined;
  /** Memory-only settings fields. */
  set(patch: { adaptStartVolume?: boolean; adaptMicDenied?: boolean }): void;
  /** The running parent link, when there is one. */
  driver(): LinkDriver | null;
  enabled(): boolean;
}

export class AdaptStartVolume {
  /** A browser that cannot report the permission state ("unknown") still told us it granted. */
  private grantedHere = false;

  constructor(private readonly host: AdaptVolumeHost) {}

  /** What the measurer may rely on: never a prompt, only the state the browser reports. */
  async permission(): Promise<MicrophonePermission> {
    const state = (await this.host.mic?.query()) ?? "unknown";
    return state === "unknown" && this.grantedHere ? "granted" : state;
  }

  /** Learns the browser's state without asking (page start, Settings opened). */
  async refresh(): Promise<void> {
    this.host.set({ adaptMicDenied: (await this.permission()) === "denied" });
    this.send();
  }

  /** The parent's switch. Only a switch turned on may ask the browser, and only once. */
  async switchTo(enabled: boolean): Promise<void> {
    if (!enabled) {
      this.host.set({ adaptStartVolume: false });
      this.send();
      return;
    }
    const mic = this.host.mic;
    if (!mic) return;
    let state = await mic.query();
    if (state === "denied") {
      this.host.set({ adaptStartVolume: false, adaptMicDenied: true });
      return;
    }
    if (state !== "granted") {
      state = (await mic.request()) === "granted" ? "granted" : "denied";
      this.grantedHere = state === "granted";
    }
    const granted = state === "granted";
    this.host.set({ adaptStartVolume: granted, adaptMicDenied: !granted });
    this.send();
  }

  /** Tells a parent link the setting and the permission; the core decides what they mean. */
  send(driver: LinkDriver | null = this.host.driver()): void {
    if (!driver) return;
    driver.input({ type: "set_adapt_start_volume", enabled: this.host.enabled() });
    void this.permission().then((state) =>
      driver.input({ type: "set_microphone_allowed", allowed: state === "granted" }),
    );
  }
}
