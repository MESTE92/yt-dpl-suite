import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { DemoOptions } from "../../src/backend/demoBackend";
import type { AccentColor } from "../../src/backend/types";
import { EXAMPLE_COMPLETED, EXAMPLE_QUEUE, toolStatus } from "../support/demoData";
import { openApp } from "../support/openApp";

const library = { queue: EXAMPLE_QUEUE, completed: EXAMPLE_COMPLETED };

/** Prüft die sichtbare Seite nach WCAG 2.2 AA. */
async function expectAccessible(page: Page) {
  // Während der Einblendung wäre der Kontrast noch zu niedrig.
  await page.waitForFunction(() =>
    document
      .getAnimations()
      .every(
        ({ effect }) =>
          effect?.getTiming().iterations === Infinity || !effect?.getComputedTiming().progress,
      ),
  );
  const { violations } = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"])
    .analyze();
  const summary = violations.map(({ id, nodes }) => `${id}: ${nodes.map((n) => n.html).join(" ")}`);
  expect(summary).toEqual([]);
}

/** Besucht alle Seiten und Zustände und prüft jede davon. */
async function checkAllPages(page: Page, options: DemoOptions = {}) {
  await openApp(page, { library, ...options });
  await expectAccessible(page);
  await page.locator("#video-link").fill("falsch");
  await page.keyboard.press("Enter");
  await expect(page.locator(".alert")).toBeVisible();
  await expectAccessible(page);
  await page.locator("#video-link").fill("https://example.com/watch");
  await page.keyboard.press("Enter");
  await expect(page.locator(".preview")).toBeVisible();
  await expectAccessible(page);
  for (const index of [1, 2, 3]) {
    await page.locator(".nav-item").nth(index).click();
    await expectAccessible(page);
  }
}

test("alle Seiten sind barrierefrei", async ({ page }) => checkAllPages(page));

test("auch auf Deutsch, mit großer Schrift und hohem Kontrast", async ({ page }) =>
  checkAllPages(page, {
    settings: { language: "de", textSize: "large", highContrast: true, downloadMode: "audio" },
  }));

for (const accentColor of ["amber", "sky", "lavender", "rose", "mint", "pink"] as AccentColor[]) {
  test(`die Akzentfarbe ${accentColor} hat genug Kontrast`, async ({ page }) =>
    checkAllPages(page, { settings: { accentColor } }));
}

test("die Rückfrage ist barrierefrei und hält den Fokus", async ({ page }) => {
  await openApp(page, { library });
  await page.getByRole("button", { name: /^Completed/ }).click();
  await page.getByRole("button", { name: "Clear list" }).click();
  await expect(page.getByRole("button", { name: "Keep list" })).toBeFocused();
  await expectAccessible(page);
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "Keep list" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("die Einrichtung ist barrierefrei", async ({ page }) => {
  await openApp(page, {
    tools: [
      toolStatus("ytDlp"),
      toolStatus("ffmpeg", { phase: "failed", failure: "noConnection" }),
      toolStatus("deno", { phase: "failed", failure: "noConnection" }),
    ],
  });
  await expectAccessible(page);
});
