import type { ChainToneKind } from "@guardedsleep/core-wasm";
import type { ParentMonitorState } from "../lib/contract";
import type { AlertSink, LinkSnapshot, NoiseKind, Notice } from "../lib/platform/alert-sink";
import { ParentModel, type ParentEffects } from "../lib/platform/parent-model";
import { realCore } from "./controller-fixtures";
import { FakeTime } from "./fake-time";

/** A parent model on a fake clock whose last published state is readable; shared by the model tests. */
export function parentModelHarness(sink: AlertSink, effects: ParentEffects, threshold: number) {
  const time = new FakeTime();
  let state: ParentMonitorState | null = null;
  const model = new ParentModel({
    clock: time,
    sink,
    effects,
    threshold: () => threshold,
    peerSilence: (status) => realCore.peerSilence(status),
    silenceRequestWindowMs: () => realCore.silenceRequestWindowMs(),
    gateWarning: (t, h) => realCore.gateWarning(t, h),
    onChange: (s) => (state = s),
  });
  return {
    time,
    model,
    get state(): ParentMonitorState {
      if (!state) throw new Error("nothing published yet");
      return state;
    },
  };
}

/** Recording sink and effects shared by the model tests. */
export class Sink implements AlertSink {
  log: string[] = [];
  snapshots: LinkSnapshot[] = [];
  notices: Notice[] = [];
  noise: Array<[NoiseKind, boolean]> = [];
  linkState(s: LinkSnapshot): void {
    this.snapshots.push(s);
    this.log.push("linkState");
  }
  linkLost(downMs: number): void {
    this.log.push(`linkLost:${downMs}`);
  }
  noiseAlert(kind: NoiseKind, probe: boolean): void {
    this.noise.push([kind, probe]);
    this.log.push("noiseAlert");
  }
  noiseEnded(): void {
    this.log.push("noiseEnded");
  }
  vibrate(): void {
    this.log.push("vibrate");
  }
  claimedElsewhere(active: boolean): void {
    this.log.push(`claimedElsewhere:${active}`);
  }
  stopNoiseSound(): void {
    this.log.push("stopNoiseSound");
  }
  notice(n: Notice): void {
    this.notices.push(n);
    this.log.push(`notice:${n.type}`);
  }
  chainTone(kind: ChainToneKind): void {
    this.log.push(`chainTone:${kind}`);
  }
  connectedChime(): void {
    this.log.push("connectedChime");
  }
  clear(): void {
    this.log.push("clear");
  }
}

export class Effects implements ParentEffects {
  log: string[] = [];
  /** Every mute the engine was told, in order. */
  mutes: boolean[] = [];
  muteRemote(muted: boolean): void {
    this.mutes.push(muted);
    this.log.push(`mute:${muted}`);
  }
  listenStopped(): void {
    this.log.push("listenStopped");
  }
  testAlertArrived(wallMs: number): void {
    this.log.push(`test:${wallMs}`);
  }
  alertEnded(): void {
    this.log.push("alertEnded");
  }
  pauseChanged(untilWallMs: number | null): void {
    this.log.push(`pause:${untilWallMs}`);
  }
}
