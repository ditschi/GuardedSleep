// Landing page behaviour: the simulated connection diagram, the alarm flat line and the
// site's own privacy counters. Everything is progressive: the page reads fully without it.
import { initDiagram } from "./diagram";
import { initFlatline, initProof } from "./proof";

document.documentElement.classList.add("js");
const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
initDiagram(reduced);
initFlatline(reduced);
initProof();
