import type { ListenMode } from "../contract";
import { LISTEN_MAX_MS } from "./policy";
import type { ElapsedMs } from "../time";

/** The parent's listen mode and the time limit of locked listening. */
export class ListenState {
  mode: ListenMode = "off";
  private since = 0;

  set(mode: ListenMode, now: ElapsedMs): void {
    if (mode === "on" && this.mode !== "on") this.since = now;
    this.mode = mode;
  }

  /** True when this call switched listening off. */
  turnOff(): boolean {
    if (this.mode === "off") return false;
    this.mode = "off";
    return true;
  }

  /** True when locked listening ran past its limit. */
  expired(now: ElapsedMs): boolean {
    return this.mode === "on" && now - this.since >= LISTEN_MAX_MS;
  }
}
