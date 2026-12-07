import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { SITE_BASE } from "./utils/site";

const VISION = fileURLToPath(new URL("../../../docs/concept/vision.md", import.meta.url));

/** First plain prose line of the vision document, so the test follows whatever the repository says. */
function visionSentence(): string {
  const line = readFileSync(VISION, "utf8")
    .split("\n")
    .find((l) => /^[A-Z][^*`[\]_>|#-]{60,}$/.test(l));
  if (!line) throw new Error("no plain sentence found in docs/concept/vision.md");
  return line.trim();
}

test.describe("rendered documents", () => {
  test("vision edited in the repository", async ({ page }) => {
    // spec: project-website/vision-edited-in-the-repository
    await page.goto(`${SITE_BASE}idea/vision/`);
    const text = (await page.locator("main").innerText()).replace(/[‘’]/g, "'");
    expect(text).toContain(visionSentence());
    expect(text).not.toContain("STATUS:");
  });

  test("developer follows a technical link", async ({ page }) => {
    // spec: project-website/developer-follows-a-technical-link
    await page.goto(`${SITE_BASE}docs/`);
    const section = page.getByTestId("technical-links");
    const links = section.locator("a");
    expect(await links.count()).toBeGreaterThan(0);
    for (const link of await links.all()) {
      await expect(link).toHaveAttribute(
        "href",
        /^https:\/\/github\.com\/ditschi\/GuardedSleep(\/|$)/,
      );
      await expect(link.locator("svg.ext")).toHaveCount(1);
      await expect(link.locator(".sr")).toContainText("external link");
    }
  });
});
