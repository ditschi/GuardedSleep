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

interface DiagramState {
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

function place(el: Element, path: SVGGeometryElement, length: number, t: number): void {
  const point = path.getPointAtLength(Math.max(0, Math.min(1, t)) * length);
  el.setAttribute("transform", `translate(${point.x} ${point.y})`);
}

export function initDiagram(reduced: boolean): void {
  const host = document.getElementById("hero-dia");
  const statusEl = document.getElementById("hero-status");
  const svg = host?.querySelector<SVGSVGElement>("svg");
  const link = svg?.querySelector<SVGGeometryElement>(".p-link");
  const pulse = svg?.querySelector<SVGGElement>(".pulse");
  const meter = svg?.querySelector<SVGGElement>(".mtr");
  if (!host || !statusEl || !svg || !link || !pulse || !meter) return;

  svg.dataset.animating = String(!reduced);
  const length = link.getTotalLength();
  const heartbeats = [...svg.querySelectorAll<SVGElement>(".hb circle")];
  const state: DiagramState = {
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

  // The input meter lives inside the baby node: bars drawn bottom-up from y=34.
  const bars: SVGRectElement[] = [];
  for (let i = 0; i < BAR_COUNT; i++) {
    const bar = document.createElementNS(SVG_NS, "rect");
    bar.setAttribute("x", String(i * 8));
    bar.setAttribute("width", "5");
    bar.setAttribute("rx", "1.5");
    meter.appendChild(bar);
    bars.push(bar);
  }
  const levels: number[] = bars.map(() => 0.12);
  const setBar = (index: number, value: number): void => {
    const bar = bars[index];
    if (!bar) return;
    const height = Math.max(3, Math.round(value * BAR_MAX));
    bar.setAttribute("height", String(height));
    bar.setAttribute("y", String(34 - height));
  };
  bars.forEach((_, i) => setBar(i, reduced ? (26 + Math.abs(Math.sin(i * 1.7)) * 52) / 100 : 0.14));

  const refresh = (): void => {
    statusEl.dataset.k = state.phase;
    const label = statusEl.lastElementChild;
    if (label)
      label.textContent =
        STATUS_TEXT[state.phase] + (state.route === "lan" ? " · Wi-Fi route" : "");
  };

  const draw = (dt: number): void => {
    if (reduced || !state.visible) {
      heartbeats.forEach((c, i) => place(c, link, length, (i + 0.5) / heartbeats.length));
      if (state.phase === "noise") place(pulse, link, length, 0.62);
      return;
    }
    state.time += dt / 1000;
    heartbeats.forEach((c, i) =>
      place(c, link, length, (state.time * 0.22 + i / heartbeats.length) % 1),
    );
    if (state.phase === "noise") {
      state.pulse += dt / 1000 / 1.5;
      if (state.pulse > 1.25) state.pulse = 0;
      place(pulse, link, length, Math.min(state.pulse, 1));
    }
  };

  const setPhase = (phase: Phase): void => {
    window.clearTimeout(state.escalate);
    state.phase = phase;
    state.pulse = phase === "noise" ? 0 : -1;
    if (phase === "lost") {
      if (reduced) return setPhase("alarm");
      state.escalate = window.setTimeout(() => setPhase("alarm"), 1300);
    }
    svg.setAttribute("data-phase", phase);
    refresh();
    draw(0);
  };

  let acc = 0;
  const frame = (dt: number): void => {
    acc += dt;
    if (acc < 70) return;
    acc = 0;
    const noisy = state.phase === "noise";
    const quiet = state.phase === "alarm" || state.phase === "lost";
    const value = noisy
      ? 0.6 + Math.random() * 0.4
      : quiet
        ? 0.06 + Math.random() * 0.06
        : 0.16 + Math.random() * 0.2 + (Math.random() < 0.04 ? 0.25 : 0);
    levels.shift();
    levels.push(value);
    levels.forEach((v, j) => setBar(j, v));
  };
  const loop = (ts: number): void => {
    const dt = state.last ? Math.min(60, ts - state.last) : 16;
    state.last = ts;
    if (state.visible && !reduced) {
      draw(dt);
      frame(dt);
      requestAnimationFrame(loop);
    } else {
      state.last = 0;
      state.running = false;
    }
  };
  const start = (): void => {
    if (!reduced && !state.running) {
      state.running = true;
      requestAnimationFrame(loop);
    }
  };

  // Automatic demo, stopped by any manual control.
  let auto = !reduced;
  let timer: number | undefined;
  let index = 0;
  const autoButton = document.getElementById("auto");
  const step = (): void => {
    window.clearTimeout(timer);
    if (!auto || !state.visible) return;
    const [phase, wait] = SEQUENCE[index % SEQUENCE.length] ?? (["listen", 2200] as const);
    index++;
    setPhase(phase);
    timer = window.setTimeout(step, wait);
  };
  const setAuto = (on: boolean): void => {
    auto = on;
    statusEl.setAttribute("aria-live", on ? "off" : "polite");
    if (autoButton) autoButton.textContent = on ? "Pause auto demo" : "Resume auto demo";
    window.clearTimeout(timer);
    if (on) {
      index = 0;
      step();
    }
  };

  if ("IntersectionObserver" in window) {
    new IntersectionObserver(
      (entries) => {
        state.visible = entries[0]?.isIntersecting ?? false;
        svg.classList.toggle("off", !state.visible);
        if (state.visible) {
          state.last = 0;
          start();
          if (auto) step();
        } else {
          window.clearTimeout(timer);
        }
      },
      { threshold: 0.1 },
    ).observe(host);
  }

  // Reduced motion: nothing moves on its own, so every change is user-triggered and announced.
  if (reduced) {
    statusEl.setAttribute("aria-live", "polite");
    autoButton?.remove();
  } else {
    autoButton?.addEventListener("click", () => setAuto(!auto));
  }

  const routeButtons = [
    ...document.querySelectorAll<HTMLButtonElement>("#hero-stage [data-route]"),
  ];
  for (const button of routeButtons) {
    button.addEventListener("click", () => {
      state.route = button.dataset.route ?? "net";
      svg.setAttribute("data-route", state.route);
      refresh();
      for (const other of routeButtons) {
        other.setAttribute("aria-pressed", String(other === button));
      }
    });
  }
  for (const button of document.querySelectorAll<HTMLButtonElement>("#hero-stage [data-act]")) {
    button.addEventListener("click", () => {
      if (!reduced) setAuto(false);
      statusEl.setAttribute("aria-live", "polite");
      const act = button.dataset.act;
      setPhase(act === "noise" ? "noise" : act === "cut" ? "lost" : "listen");
      if (act === "noise" && !reduced) {
        window.clearTimeout(state.noise);
        state.noise = window.setTimeout(() => {
          if (state.phase === "noise") setPhase("listen");
        }, 4200);
      }
    });
  }

  // Small screens: crop the empty margins so the diagram is drawn larger.
  const narrow = window.matchMedia("(max-width:700px)");
  const fit = (): void =>
    svg.setAttribute("viewBox", narrow.matches ? "30 14 900 408" : "0 0 960 440");
  fit();
  narrow.addEventListener("change", fit);

  setPhase("listen");
  start();
  step();
}
