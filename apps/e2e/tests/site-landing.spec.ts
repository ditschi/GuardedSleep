import { expect, test } from "@playwright/test";
import { SITE_BASE } from "./utils/site";

const HOME = SITE_BASE;
const DEVICE_WORD = /\bphones?\b(?! (call|number))/i;

/** Visible text of the section with this id, lower-cased and with whitespace collapsed. */
async function sectionText(page: import("@playwright/test").Page, id: string): Promise<string> {
  const text = await page.locator(`section#${id}`).innerText();
  return text.replace(/\s+/g, " ").toLowerCase();
}

test.describe("landing page content", () => {
  test("visitor scrolls the landing page", async ({ page }) => {
    // spec: project-website/visitor-scrolls-the-landing-page
    await page.goto(HOME);
    const ids = await page.locator("main > section[id]").evaluateAll((els) => els.map((e) => e.id));
    const order = [
      "top",
      "how",
      "evening",
      "alarm",
      "compare",
      "privacy",
      "status",
      "get",
      "notyet",
    ];
    const positions = order.map((id) => ids.indexOf(id));
    expect(
      positions.every((p) => p >= 0),
      ids.join(","),
    ).toBe(true);
    expect([...positions].sort((a, b) => a - b)).toEqual(positions);
    // The ledger sits directly before "Try it today".
    expect(ids.indexOf("get") - ids.indexOf("status")).toBe(1);
    await expect(page.locator("main > section.stakes")).toHaveCount(1);
    await expect(page.locator("main > section.closing")).toHaveCount(1);
    // Proof counters: the site's own request and cookie counts, measured by the browser.
    await expect(page.locator("#p-req")).toHaveText("0");
    await expect(page.locator("#p-cookies")).toHaveText("0");
  });

  test("visitor without internet at home", async ({ page }) => {
    // spec: project-website/visitor-without-internet-at-home
    await page.goto(HOME);
    const lan = page.locator("#how .route.lan");
    await expect(lan).toHaveAttribute("data-lan-copy", "");
    const text = ((await lan.innerText()) ?? "").toLowerCase();
    expect(text).toMatch(/same wi-?fi/);
    expect(text).toMatch(/without (any )?internet|no internet/);
    expect(text).not.toMatch(/planned|not finished|does not work/);
    expect(await page.locator("[data-lan-copy]").count()).toBeGreaterThan(2);
    await page.goto(`${SITE_BASE}faq/`);
    const answer = (
      (await page.locator("[data-lan-copy]:has(#q6)").innerText()) ?? ""
    ).toLowerCase();
    expect(answer).toMatch(/yes/);
    expect(answer).toMatch(/same wi-?fi/);
    expect(answer).not.toMatch(/planned/);
  });

  test("visitor asks about video", async ({ page }) => {
    // spec: project-website/visitor-asks-about-video
    await page.goto(`${SITE_BASE}faq/`);
    await expect(page.locator("#q-video")).toHaveCount(1);
    await expect(page.locator("#q-video")).toContainText(/video/i);
    await page.goto(HOME);
    const items = await page.locator("#status li, #status p, #how li, #compare td").allInnerTexts();
    expect(items.filter((t) => /\bno video\b/i.test(t))).toEqual([]);
  });

  test("evening example", async ({ page }) => {
    // spec: project-website/evening-example
    await page.goto(HOME);
    const text = await sectionText(page, "evening");
    expect(text).toMatch(/cooking/);
    expect(text).toMatch(/\btv\b/);
    expect(text).toMatch(/toilet|basement/);
    expect(text).toMatch(/about 20 seconds/);
    expect(text).toMatch(/about a minute/);
    expect(text).toMatch(/back in reach/);
    expect(text).not.toMatch(/\bcar\b|tunnel/);
  });

  test("parent on the dance floor", async ({ page }) => {
    // spec: project-website/parent-on-the-dance-floor
    await page.goto(HOME);
    const scene = (await page.locator("#loud-room").innerText()).toLowerCase();
    for (const word of ["vibration", "screen", "level meter", "alarm colours"]) {
      expect(scene).toContain(word);
    }
    const honest = (await page.locator("#loud-room .honest").innerText()).toLowerCase();
    expect(honest).toContain("table mode");
    expect(honest).toContain("not built");
  });

  test("visitor reads the steps", async ({ page }) => {
    // spec: project-website/visitor-reads-the-steps
    for (const path of [HOME, `${SITE_BASE}faq/`, `${SITE_BASE}docs/install/`]) {
      await page.goto(path);
      const text = await page.locator("main").innerText();
      expect(text.match(DEVICE_WORD)?.[0], path).toBeUndefined();
      expect(text, path).not.toMatch(/install (it )?twice/i);
    }
    await page.goto(HOME);
    await expect(page.locator("#how .three")).toContainText("Two devices");
  });
});
