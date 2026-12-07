// The simulated connection diagram. It never claims to be live data: the page labels it a
// simulation and writes every state out in text, so nothing depends on this script.

type Phase = "listen" | "noise" | "lost" | "alarm";

const STATUS_TEXT: Record<Phase, string> = {
  listen: "Link healthy · listening",
  noise: "Noise · parent alerted",
  lost: "Link lost · no heartbeat",
  alarm: "ALARM · link lost",
};
const SEQUENCE: ReadonlyArray<readonly [Phase, number]> = [
  ["listen", 2200],
  ["noise", 3200],
  ["listen", 1800],
  ["lost", 1300],
  ["alarm", 3800],
];
const SVG_NS = "http://www.w3.org/2000/svg";
const BAR_COUNT = 18;
const BAR_MAX = 40;

const NOISE_HOLD_MS = 4200;
const LOST_TO_ALARM_MS = 1300;
const PULSE_X = 0.62;

interface DiagramState {
  readonly reduced: boolean;
  phase: Phase;
  route: string;
  visible: boolean;
  running: boolean;
  time: number;
  pulse: number;
  last: number;
  escalate: number | undefined;
  noise: number | undefined;
}

/** The elements the diagram animates; the script does nothing when any of them is missing. */
interface Parts {
  host: HTMLElement;
  statusEl: HTMLElement;
  svg: SVGSVGElement;
  link: SVGGeometryElement;
  pulse: SVGGElement;
  meter: SVGGElement;
  autoButton: HTMLElement | null;
}

/** The heartbeat path and the dots that travel along it. */
interface Track {
  link: SVGGeometryElement;
  pulse: SVGGElement;
  length: number;
  heartbeats: SVGElement[];
}

interface Meter {
  push(value: number): void;
}

interface View {
  refresh(): void;
  setPhase(phase: Phase): void;
}

interface AutoDemo {
  isOn(): boolean;
  set(on: boolean): void;
  step(): void;
  pause(): void;
}

type PartLookup = { [K in Exclude<keyof Parts, "autoButton">]: Parts[K] | null | undefined };

const isFound = (
  lookup: PartLookup,
): lookup is { [K in keyof PartLookup]: NonNullable<PartLookup[K]> } =>
  Object.values(lookup).every((part) => part != null);

function findParts(): Parts | null {
  const host = document.getElementById("hero-dia");
  const svg = host?.querySelector<SVGSVGElement>("svg");
  const lookup: PartLookup = {
    host,
    statusEl: document.getElementById("hero-status"),
    svg,
    link: svg?.querySelector<SVGGeometryElement>(".p-link"),
    pulse: svg?.querySelector<SVGGElement>(".pulse"),
    meter: svg?.querySelector<SVGGElement>(".mtr"),
  };
  return isFound(lookup) ? { ...lookup, autoButton: document.getElementById("auto") } : null;
}

function newState(reduced: boolean): DiagramState {
  return {
    reduced,
    phase: "listen",
    route: "net",
    visible: !("IntersectionObserver" in window),
    running: false,
    time: 0,
    pulse: -1,
    last: 0,
    escalate: undefined,
    noise: undefined,
  };
}

function place(el: Element, path: SVGGeometryElement, length: number, t: number): void {
  const point = path.getPointAtLength(Math.max(0, Math.min(1, t)) * length);
  el.setAttribute("transform", `translate(${point.x} ${point.y})`);
}

function createTrack({ svg, link, pulse }: Parts): Track {
  return {
    link,
    pulse,
    length: link.getTotalLength(),
    heartbeats: [...svg.querySelectorAll<SVGElement>(".hb circle")],
  };
}

const placeBeat = (track: Track, el: Element, t: number): void =>
  place(el, track.link, track.length, t);

/** Resting positions: the dots spread evenly and the noise pulse sits at a fixed point. */
function drawStill(track: Track, state: DiagramState): void {
  track.heartbeats.forEach((c, i) => placeBeat(track, c, (i + 0.5) / track.heartbeats.length));
  if (state.phase === "noise") placeBeat(track, track.pulse, PULSE_X);
}

function drawMoving(track: Track, state: DiagramState, dt: number): void {
  state.time += dt / 1000;
  track.heartbeats.forEach((c, i) =>
    placeBeat(track, c, (state.time * 0.22 + i / track.heartbeats.length) % 1),
  );
  if (state.phase !== "noise") return;
  state.pulse += dt / 1000 / 1.5;
  if (state.pulse > 1.25) state.pulse = 0;
  placeBeat(track, track.pulse, Math.min(state.pulse, 1));
}

function draw(track: Track, state: DiagramState, dt: number): void {
  const still = state.reduced || !state.visible;
  if (still) drawStill(track, state);
  else drawMoving(track, state, dt);
}

/** The input meter lives inside the baby node: bars drawn bottom-up from y=34. */
function createMeter(host: SVGGElement, reduced: boolean): Meter {
  const bars: SVGRectElement[] = [];
  for (let i = 0; i < BAR_COUNT; i++) {
    const bar = document.createElementNS(SVG_NS, "rect");
    bar.setAttribute("x", String(i * 8));
    bar.setAttribute("width", "5");
    bar.setAttribute("rx", "1.5");
    host.appendChild(bar);
    bars.push(bar);
  }
  const setBar = (index: number, value: number): void => {
    const bar = bars[index];
    if (!bar) return;
    const height = Math.max(3, Math.round(value * BAR_MAX));
    bar.setAttribute("height", String(height));
    bar.setAttribute("y", String(34 - height));
  };
  bars.forEach((_, i) => setBar(i, reduced ? (26 + Math.abs(Math.sin(i * 1.7)) * 52) / 100 : 0.14));
  const levels: number[] = bars.map(() => 0.12);
  return {
    push(value) {
      levels.shift();
      levels.push(value);
      levels.forEach((v, j) => setBar(j, v));
    },
  };
}

function nextLevel(phase: Phase): number {
  if (phase === "noise") return 0.6 + Math.random() * 0.4;
  if (phase === "alarm" || phase === "lost") return 0.06 + Math.random() * 0.06;
  return 0.16 + Math.random() * 0.2 + (Math.random() < 0.04 ? 0.25 : 0);
}

function createView(parts: Parts, state: DiagramState, track: Track): View {
  const { statusEl, svg } = parts;
  const refresh = (): void => {
    statusEl.dataset.k = state.phase;
    const label = statusEl.lastElementChild;
    if (label)
      label.textContent =
        STATUS_TEXT[state.phase] + (state.route === "lan" ? " · Wi-Fi route" : "");
  };
  const setPhase = (phase: Phase): void => {
    window.clearTimeout(state.escalate);
    state.phase = phase;
    state.pulse = phase === "noise" ? 0 : -1;
    if (phase === "lost") {
      if (state.reduced) return setPhase("alarm");
      state.escalate = window.setTimeout(() => setPhase("alarm"), LOST_TO_ALARM_MS);
    }
    svg.setAttribute("data-phase", phase);
    refresh();
    draw(track, state, 0);
  };
  return { refresh, setPhase };
}

/** The animation loop; it stops itself when the diagram is off screen or motion is reduced. */
function createLoop(state: DiagramState, track: Track, meter: Meter): () => void {
  let acc = 0;
  const frame = (dt: number): void => {
    acc += dt;
    if (acc < 70) return;
    acc = 0;
    meter.push(nextLevel(state.phase));
  };
  const loop = (ts: number): void => {
    const dt = state.last ? Math.min(60, ts - state.last) : 16;
    state.last = ts;
    if (state.visible && !state.reduced) {
      draw(track, state, dt);
      frame(dt);
      requestAnimationFrame(loop);
    } else {
      state.last = 0;
      state.running = false;
    }
  };
  return () => {
    if (state.reduced || state.running) return;
    state.running = true;
    requestAnimationFrame(loop);
  };
}

/** Automatic demo, stopped by any manual control. */
function createAutoDemo(parts: Parts, state: DiagramState, view: View): AutoDemo {
  let auto = !state.reduced;
  let timer: number | undefined;
  let index = 0;
  const step = (): void => {
    window.clearTimeout(timer);
    if (!auto || !state.visible) return;
    const [phase, wait] = SEQUENCE[index % SEQUENCE.length] ?? (["listen", 2200] as const);
    index++;
    view.setPhase(phase);
    timer = window.setTimeout(step, wait);
  };
  const set = (on: boolean): void => {
    auto = on;
    parts.statusEl.setAttribute("aria-live", on ? "off" : "polite");
    if (parts.autoButton)
      parts.autoButton.textContent = on ? "Pause auto demo" : "Resume auto demo";
    window.clearTimeout(timer);
    if (!on) return;
    index = 0;
    step();
  };
  return { isOn: () => auto, set, step, pause: () => window.clearTimeout(timer) };
}

/** Runs the animation only while the diagram is on screen. */
function watchVisibility(
  { host, svg }: Parts,
  state: DiagramState,
  startLoop: () => void,
  demo: AutoDemo,
): void {
  if (!("IntersectionObserver" in window)) return;
  new IntersectionObserver(
    (entries) => {
      state.visible = entries[0]?.isIntersecting ?? false;
      svg.classList.toggle("off", !state.visible);
      if (!state.visible) return demo.pause();
      state.last = 0;
      startLoop();
      if (demo.isOn()) demo.step();
    },
    { threshold: 0.1 },
  ).observe(host);
}

/** Reduced motion: nothing moves on its own, so every change is user-triggered and announced. */
function applyMotionPreference(parts: Parts, state: DiagramState, demo: AutoDemo): void {
  if (!state.reduced) {
    parts.autoButton?.addEventListener("click", () => demo.set(!demo.isOn()));
    return;
  }
  parts.statusEl.setAttribute("aria-live", "polite");
  parts.autoButton?.remove();
}

function wireRouteButtons(parts: Parts, state: DiagramState, view: View): void {
  const buttons = [...document.querySelectorAll<HTMLButtonElement>("#hero-stage [data-route]")];
  for (const button of buttons) {
    button.addEventListener("click", () => {
      state.route = button.dataset.route ?? "net";
      parts.svg.setAttribute("data-route", state.route);
      view.refresh();
      for (const other of buttons) other.setAttribute("aria-pressed", String(other === button));
    });
  }
}

const phaseForAct = (act: string | undefined): Phase =>
  act === "noise" ? "noise" : act === "cut" ? "lost" : "listen";

function wireActButtons(parts: Parts, state: DiagramState, view: View, demo: AutoDemo): void {
  for (const button of document.querySelectorAll<HTMLButtonElement>("#hero-stage [data-act]")) {
    button.addEventListener("click", () => {
      if (!state.reduced) demo.set(false);
      parts.statusEl.setAttribute("aria-live", "polite");
      const act = button.dataset.act;
      view.setPhase(phaseForAct(act));
      if (act !== "noise" || state.reduced) return;
      window.clearTimeout(state.noise);
      state.noise = window.setTimeout(() => {
        if (state.phase === "noise") view.setPhase("listen");
      }, NOISE_HOLD_MS);
    });
  }
}

/** Small screens: crop the empty margins so the diagram is drawn larger. */
function fitViewBox(svg: SVGSVGElement): void {
  const narrow = window.matchMedia("(max-width:700px)");
  const fit = (): void =>
    svg.setAttribute("viewBox", narrow.matches ? "30 14 900 408" : "0 0 960 440");
  fit();
  narrow.addEventListener("change", fit);
}

export function initDiagram(reduced: boolean): void {
  const parts = findParts();
  if (!parts) return;
  parts.svg.dataset.animating = String(!reduced);
  const state = newState(reduced);
  const track = createTrack(parts);
  const meter = createMeter(parts.meter, reduced);
  const view = createView(parts, state, track);
  const startLoop = createLoop(state, track, meter);
  const demo = createAutoDemo(parts, state, view);

  watchVisibility(parts, state, startLoop, demo);
  applyMotionPreference(parts, state, demo);
  wireRouteButtons(parts, state, view);
  wireActButtons(parts, state, view, demo);
  fitViewBox(parts.svg);

  view.setPhase("listen");
  startLoop();
  demo.step();
}
