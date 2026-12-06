import type { ParentMonitorState } from "../lib/contract";
import type { AlertSink } from "../lib/platform/alert-sink";
import { ParentModel, type ParentEffects } from "../lib/platform/parent-model";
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
