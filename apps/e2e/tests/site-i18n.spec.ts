import { expect, test, type Page } from "@playwright/test";
import { SITE_BASE } from "./utils/site";

const LANGS = ["de", "fr", "es"] as const;
const PAGES = ["", "docs/", "faq/"];

const LANDING_IDS = ["how", "evening", "alarm", "status", "compare", "privacy", "get"];
const FAQ_IDS = ["q1", "q-video", "q4", "q-server", "q-install"];

const mainIds = (page: Page): Promise<string[]> =>
  page.locator("main [id]").evaluateAll((els) => els.map((e) => e.id));

async function expectLandingSections(page: Page, path: string, english: string[]): Promise<void> {
  const ids = await mainIds(page);
  for (const id of LANDING_IDS) {
    expect(english, id).toContain(id);
    expect(ids, `${path} #${id}`).toContain(id);
  }
}

async function expectFaqQuestions(page: Page, path: string): Promise<void> {
  for (const id of FAQ_IDS) {
    await expect(page.locator(`#${id}`), `${path} #${id}`).toHaveCount(1);
  }
}

async function expectTranslatedPage(
  page: Page,
  lang: string,
  sub: string,
  english: { ids: string[]; h1: string },
): Promise<void> {
  const path = `${SITE_BASE}${lang}/${sub}`;
  const response = await page.goto(path);
  expect(response?.status(), path).toBe(200);
  await expect(page.locator("html"), path).toHaveAttribute("lang", lang);
  expect(await page.locator("h1").first().innerText(), path).not.toBe(english.h1);
  if (sub === "") await expectLandingSections(page, path, english.ids);
  if (sub === "faq/") await expectFaqQuestions(page, path);
}

test.describe("site languages", () => {
  test("german visitor", async ({ page }) => {
    // spec: project-website/german-visitor
    for (const lang of LANGS) {
      await page.goto(SITE_BASE);
      const english = {
        ids: await mainIds(page),
        h1: await page.locator("h1").first().innerText(),
      };
      for (const sub of PAGES) await expectTranslatedPage(page, lang, sub, english);
    }
  });

  test("visitor switches language", async ({ page }) => {
    // spec: project-website/visitor-switches-language
    await page.goto(`${SITE_BASE}faq/`);
    await page.getByTestId("language-switcher").locator("summary").click();
    await page.getByTestId("language-switcher").getByRole("link", { name: "Deutsch" }).click();
    await expect(page).toHaveURL(/\/GuardedSleep\/de\/faq\/$/);
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
  });

  test("rendered document in german", async ({ page }) => {
    // spec: project-website/rendered-document-in-german
    await page.goto(`${SITE_BASE}de/idea/vision/`);
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
    await expect(page.locator("main")).toContainText("nur auf Englisch");
    await expect(page.locator("main")).toContainText("Vision");
  });

  test("translated page footer", async ({ page }) => {
    // spec: project-website/translated-page-footer
    for (const lang of LANGS) {
      for (const sub of PAGES) {
        await page.goto(`${SITE_BASE}${lang}/${sub}`);
        await expect(page.getByTestId("machine-translated"), `${lang}/${sub}`).toBeVisible();
      }
    }
    await page.goto(SITE_BASE);
    await expect(page.getByTestId("machine-translated")).toHaveCount(0);
  });

  test("translation missing", async ({ page }) => {
    // spec: project-website/translation-missing
    const response = await page.goto(`${SITE_BASE}de/docs/install/`);
    expect(response?.status()).toBe(200);
    await expect(page.locator("main")).toContainText("nur auf Englisch");
    await expect(page.locator("main h1")).toContainText("Install");
  });
});
