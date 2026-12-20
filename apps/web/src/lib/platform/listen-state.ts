import type { ListenMode } from "../contract";
import type { ElapsedMs } from "../time";

/**
 * The parent's Listen as the core reports it: the mode and the end time of its one timer
 * (`listen_until`). The page counts no time; the core ends the Listen with `listen_changed`.
 */
export class ListenState {
  mode: ListenMode = "off";
  until: ElapsedMs | null = null;

  /** True when this call switched listening off. */
  turnOff(): boolean {
    this.until = null;
    if (this.mode === "off") return false;
    this.mode = "off";
    return true;
  }
}
