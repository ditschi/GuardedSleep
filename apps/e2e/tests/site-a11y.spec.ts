import { readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

const DIST = fileURLToPath(new URL("../../site/dist/", import.meta.url));
const REPO = "https://ditschi.github.io/GuardedSleep/fdroid/dev/repo";
const KEY_PAGES = [
  "/GuardedSleep/",
  "/GuardedSleep/docs/",
  "/GuardedSleep/faq/",
  "/GuardedSleep/idea/vision/",
];

/** Every built page, as a site path; the search index and the 404 page are not pages to read. */
function builtPages(dir = DIST): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === "pagefind" ? [] : builtPages(path);
    if (name !== "index.html") return [];
    return [`/GuardedSleep/${relative(DIST, dir)}/`.replace("//", "/")];
  });
}

test.describe("narrow and wide screens", () => {
  for (const width of [390, 1440]) {
    test(`no horizontal scroll at ${width} px`, async ({ page }) => {
      // spec: project-website/narrow-and-wide-screens
      test.setTimeout(180_000);
      await page.setViewportSize({ width, height: 900 });
      const pages = builtPages();
      expect(pages.length).toBeGreaterThan(10);
      for (const path of pages) {
        await page.goto(path);
        const overflow = await page.evaluate(
          () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        expect(overflow, `${path} at ${width} px`).toBeLessThanOrEqual(0);
      }
    });
  }
});

test.describe("reduced motion", () => {
  test("nothing animates when the visitor asks for less motion", async ({ page }) => {
    // spec: project-website/reduced-motion-requested
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/GuardedSleep/");
    await page.waitForTimeout(500);
    const running = await page.evaluate(() =>
      document
        .getAnimations()
        .filter((a) => a.playState === "running")
        .map((a) => (a.effect?.target as Element | null)?.className ?? "?"),
    );
    expect(running).toEqual([]);
    const diagram = page.getByTestId("diagram");
    if ((await diagram.count()) > 0)
      await expect(diagram).toHaveAttribute("data-animating", "false");
  });
});

test.describe("javascript disabled", () => {
  test.use({ javaScriptEnabled: false });

  test("text stays readable without scripts", async ({ page }) => {
    // spec: project-website/javascript-disabled
    for (const path of ["/GuardedSleep/", "/GuardedSleep/docs/", "/GuardedSleep/faq/"]) {
      await page.goto(path);
      const text = (await page.locator("main").textContent()) ?? "";
      expect(text.trim().length, path).toBeGreaterThan(200);
    }
    await page.goto("/GuardedSleep/");
    const fdroid = (await page.getByTestId("fdroid-section").textContent()) ?? "";
    expect(fdroid).toContain(REPO);
    expect(fdroid).toContain("B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE");
  });
});

test.describe("automated accessibility check", () => {
  for (const path of KEY_PAGES) {
    test(`axe finds nothing serious on ${path}`, async ({ page }) => {
      // spec: project-website/automated-accessibility-check
      await page.goto(path);
      const results = await new AxeBuilder({ page }).analyze();
      const bad = results.violations.filter(
        (v) => v.impact === "serious" || v.impact === "critical",
      );
      expect(
        bad.map(
          (v) =>
            `${v.id}: ${v.nodes
              .map((n) => n.target.join(" "))
              .slice(0, 3)
              .join(" | ")}`,
        ),
      ).toEqual([]);
    });
  }
});
