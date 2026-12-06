import { expect, test } from "@playwright/test";

const LANGS = ["de", "fr", "es"] as const;
const PAGES = ["", "docs/", "faq/"];

test.describe("site languages", () => {
  test("german visitor", async ({ page }) => {
    // spec: project-website/german-visitor
    for (const lang of LANGS) {
      await page.goto("/GuardedSleep/");
      const english = await page.locator("main [id]").evaluateAll((els) => els.map((e) => e.id));
      const englishH1 = await page.locator("h1").first().innerText();
      for (const sub of PAGES) {
        const path = `/GuardedSleep/${lang}/${sub}`;
        const response = await page.goto(path);
        expect(response?.status(), path).toBe(200);
        await expect(page.locator("html"), path).toHaveAttribute("lang", lang);
        const h1 = await page.locator("h1").first().innerText();
        expect(h1, path).not.toBe(englishH1);
        if (sub === "") {
          const ids = await page.locator("main [id]").evaluateAll((els) => els.map((e) => e.id));
          for (const id of ["how", "evening", "alarm", "status", "compare", "privacy", "get"]) {
            expect(english, id).toContain(id);
            expect(ids, `${path} #${id}`).toContain(id);
          }
        }
        if (sub === "faq/") {
          for (const id of ["q1", "q-video", "q4", "q-server", "q-install"]) {
            await expect(page.locator(`#${id}`), `${path} #${id}`).toHaveCount(1);
          }
        }
      }
    }
  });

  test("visitor switches language", async ({ page }) => {
    // spec: project-website/visitor-switches-language
    await page.goto("/GuardedSleep/faq/");
    await page.getByTestId("language-switcher").locator("summary").click();
    await page.getByTestId("language-switcher").getByRole("link", { name: "Deutsch" }).click();
    await expect(page).toHaveURL(/\/GuardedSleep\/de\/faq\/$/);
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
  });

  test("rendered document in german", async ({ page }) => {
    // spec: project-website/rendered-document-in-german
    await page.goto("/GuardedSleep/de/idea/vision/");
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
    await expect(page.locator("main")).toContainText("nur auf Englisch");
    await expect(page.locator("main")).toContainText("Vision");
  });

  test("translated page footer", async ({ page }) => {
    // spec: project-website/translated-page-footer
    for (const lang of LANGS) {
      for (const sub of PAGES) {
        await page.goto(`/GuardedSleep/${lang}/${sub}`);
        await expect(page.getByTestId("machine-translated"), `${lang}/${sub}`).toBeVisible();
      }
    }
    await page.goto("/GuardedSleep/");
    await expect(page.getByTestId("machine-translated")).toHaveCount(0);
  });

  test("translation missing", async ({ page }) => {
    // spec: project-website/translation-missing
    const response = await page.goto("/GuardedSleep/de/docs/install/");
    expect(response?.status()).toBe(200);
    await expect(page.locator("main")).toContainText("nur auf Englisch");
    await expect(page.locator("main h1")).toContainText("Install");
  });
});
