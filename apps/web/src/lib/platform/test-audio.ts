/*
 * Fake Web Audio and media streams for the audio tests. Test-only. Nodes record their connections
 * and parameters; analysers return samples a test queues; oscillators log what was started.
 */

export class FakeParam {
  value = 1;
  ramps: Array<[string, number, number]> = [];
  cancelled: number[] = [];
  cancelScheduledValues(t: number): void {
    this.cancelled.push(t);
  }
  setValueAtTime(v: number, t: number): void {
    this.ramps.push(["set", v, t]);
  }
  linearRampToValueAtTime(v: number, t: number): void {
    this.ramps.push(["ramp", v, t]);
  }
}

export class FakeNode {
  readonly to: FakeNode[] = [];
  disconnected = false;
  connect(node: FakeNode): FakeNode {
    this.to.push(node);
    return node;
  }
  /** Without an argument every connection goes, like `AudioNode.disconnect()`. */
  disconnect(): void {
    this.disconnected = true;
    this.to.length = 0;
  }
}

export class FakeCompressor extends FakeNode {
  threshold = new FakeParam();
  knee = new FakeParam();
  ratio = new FakeParam();
  attack = new FakeParam();
  release = new FakeParam();
}

export class FakeShaper extends FakeNode {
  curve: Float32Array | null = null;
}

export class FakeGain extends FakeNode {
  gain = new FakeParam();
}

export class FakeAnalyser extends FakeNode {
  fftSize = 2048;
  /** What the next `getFloatTimeDomainData` call fills in (cycled). */
  samples: number[] = [];
  getFloatTimeDomainData(buffer: Float32Array): void {
    for (let i = 0; i < buffer.length; i++) buffer[i] = this.samples[i % this.samples.length] ?? 0;
  }
}

export class FakeOscillator extends FakeNode {
  frequency = new FakeParam();
  started: number | null = null;
  stopped: number | null = null;
  onended: (() => void) | null = null;
  start(at = 0): void {
    this.started = at;
  }
  stop(at = 0): void {
    this.stopped = at;
  }
}

export class FakeTrack {
  stopped = false;
  enabled = true;
  constructor(readonly kind = "audio") {}
  stop(): void {
    this.stopped = true;
  }
}

export class FakeStream {
  constructor(readonly tracks: FakeTrack[] = [new FakeTrack()]) {}
  getTracks(): FakeTrack[] {
    return this.tracks;
  }
  getAudioTracks(): FakeTrack[] {
    return this.tracks.filter((t) => t.kind === "audio");
  }
}

export class FakeSource extends FakeNode {
  constructor(readonly stream: FakeStream) {
    super();
  }
}

export class FakeDestination extends FakeNode {
  stream = new FakeStream();
}

export class FakeAudioContext {
  state: "suspended" | "running" = "suspended";
  currentTime = 0;
  destination = new FakeNode();
  resumeCalls = 0;
  allowResume = true;
  /** Every node the code under test created, in creation order. */
  private readonly nodes: FakeNode[] = [];
  private readonly listeners: Array<() => void> = [];

  addEventListener(_type: string, fn: () => void): void {
    this.listeners.push(fn);
  }
  setState(state: "suspended" | "running"): void {
    this.state = state;
    for (const l of this.listeners) l();
  }
  resume(): Promise<void> {
    this.resumeCalls++;
    if (this.allowResume) this.state = "running";
    return Promise.resolve();
  }

  /** The nodes of one kind that were created. */
  private created<T extends FakeNode>(kind: abstract new (...args: never[]) => T): T[] {
    return this.nodes.filter((node): node is T => node instanceof kind);
  }
  private make<T extends FakeNode>(node: T): T {
    this.nodes.push(node);
    return node;
  }

  get analysers(): FakeAnalyser[] {
    return this.created(FakeAnalyser);
  }
  get oscillators(): FakeOscillator[] {
    return this.created(FakeOscillator);
  }
  get gains(): FakeGain[] {
    return this.created(FakeGain);
  }
  get compressors(): FakeCompressor[] {
    return this.created(FakeCompressor);
  }
  get shapers(): FakeShaper[] {
    return this.created(FakeShaper);
  }
  get sources(): FakeSource[] {
    return this.created(FakeSource);
  }
  get destinations(): FakeDestination[] {
    return this.created(FakeDestination);
  }

  createAnalyser(): FakeAnalyser {
    return this.make(new FakeAnalyser());
  }
  createGain(): FakeGain {
    return this.make(new FakeGain());
  }
  createDynamicsCompressor(): FakeCompressor {
    return this.make(new FakeCompressor());
  }
  createWaveShaper(): FakeShaper {
    return this.make(new FakeShaper());
  }
  createOscillator(): FakeOscillator {
    return this.make(new FakeOscillator());
  }
  createMediaStreamSource(stream: FakeStream): FakeSource {
    return this.make(new FakeSource(stream));
  }
  createMediaStreamDestination(): FakeDestination {
    return this.make(new FakeDestination());
  }
}

export const asContext = (c: FakeAudioContext): AudioContext => c as unknown as AudioContext;
export const asStream = (s: FakeStream): MediaStream => s as unknown as MediaStream;
