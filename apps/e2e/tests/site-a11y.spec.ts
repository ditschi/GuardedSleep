import { readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { REPO_FINGERPRINT, REPO_URL, SITE_BASE } from "./utils/site";

const DIST = fileURLToPath(new URL("../../site/dist/", import.meta.url));
const KEY_PAGES = [SITE_BASE, `${SITE_BASE}docs/`, `${SITE_BASE}faq/`, `${SITE_BASE}idea/vision/`];

/** Every built page, as a site path; the search index and the 404 page are not pages to read. */
function builtPages(dir = DIST): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === "pagefind" ? [] : builtPages(path);
    if (name !== "index.html") return [];
    return [`${SITE_BASE}${relative(DIST, dir)}/`.replace("//", "/")];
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
    await page.goto(SITE_BASE);
    await page.waitForTimeout(500);
    const running = await page.evaluate(() =>
      document
        .getAnimations()
        .filter((a) => a.playState === "running")
        .map(
          (a) => ((a.effect as KeyframeEffect | null)?.target as Element | null)?.className ?? "?",
        ),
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
    for (const path of [SITE_BASE, `${SITE_BASE}docs/`, `${SITE_BASE}faq/`]) {
      await page.goto(path);
      const text = (await page.locator("main").textContent()) ?? "";
      expect(text.trim().length, path).toBeGreaterThan(200);
    }
    await page.goto(SITE_BASE);
    const fdroid = (await page.getByTestId("fdroid-section").textContent()) ?? "";
    expect(fdroid).toContain(REPO_URL);
    expect(fdroid).toContain(REPO_FINGERPRINT);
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
