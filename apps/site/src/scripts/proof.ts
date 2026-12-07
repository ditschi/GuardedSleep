// The two proof counters and the flat line. The counters are measured in the visitor's browser
// after load (and again once fonts are ready), so the claim is checkable, not asserted.

function byId(id: string): HTMLElement | null {
  return document.getElementById(id);
}

export function initProof(): void {
  const measure = (): void => {
    const other = performance.getEntriesByType("resource").filter((entry) => {
      try {
        const url = new URL(entry.name);
        return url.protocol !== location.protocol || url.host !== location.host;
      } catch {
        return false;
      }
    }).length;
    const cookies = document.cookie ? document.cookie.split(";").length : 0;
    const req = byId("p-req");
    const ck = byId("p-cookies");
    if (req) req.textContent = String(other);
    if (ck) ck.textContent = String(cookies);
    for (const id of ["p-n1", "p-n2"]) byId(id)?.remove();
    const note = byId("p-note");
    if (note) {
      note.textContent =
        "Measured just now by your own browser, not claimed by us. This website uses no analytics, no third-party fonts and no CDNs, and you can check in the network tab.";
    }
  };
  if (document.readyState === "complete") measure();
  else window.addEventListener("load", measure);
  void document.fonts?.ready.then(measure);
}

/** The flat line draws and turns red when the alarm section arrives; the resting state is static. */
export function initFlatline(reduced: boolean): void {
  const line = byId("flatline");
  const canAnimate = !reduced && "IntersectionObserver" in window;
  if (!line || !canAnimate) return;
  line.classList.add("pre");
  const done = (): void => {
    line.classList.remove("pre");
    line.classList.add("in");
  };
  new IntersectionObserver(
    (entries, observer) => {
      if (entries[0]?.isIntersecting) {
        requestAnimationFrame(done);
        observer.disconnect();
      }
    },
    { threshold: 0.5 },
  ).observe(line);
  window.addEventListener("beforeprint", done);
}
