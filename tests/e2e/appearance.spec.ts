import { expect, test, type Page } from "@playwright/test";
import type { TextSize } from "../../src/backend/types";
import { completedEntry, EXAMPLE_COMPLETED, EXAMPLE_QUEUE, queueEntry } from "../support/demoData";
import { openApp } from "../support/openApp";

const LONG_TITLE = "Ein_sehr_langer_Titel_ohne_Leerzeichen_".repeat(8);

/** Anzahl der Animationen, die gerade laufen. */
const countAnimations = (page: Page) => page.evaluate(() => document.getAnimations().length);

/** Nichts darf seitlich aus dem Fenster ragen. */
async function expectNoHorizontalOverflow(page: Page) {
  const overflow = await page.evaluate(() =>
    [
      ...document.querySelectorAll(
        "main, .sidebar, .title-bar, .card, .segments, .button, .nav-item",
      ),
    ]
      .filter((element) => element.scrollWidth > element.clientWidth + 1)
      .map((element) => element.className || element.tagName),
  );
  expect(overflow).toEqual([]);
}

for (const textSize of ["small", "medium", "large"] as TextSize[]) {
  test(`im kleinsten Fenster passt alles, Schrift ${textSize}`, async ({ page }) => {
    await page.setViewportSize({ width: 900, height: 512 });
    await openApp(page, {
      settings: { language: "de", textSize },
      library: {
        queue: [...EXAMPLE_QUEUE, queueEntry({ id: "lang", title: LONG_TITLE })],
        completed: [...EXAMPLE_COMPLETED, completedEntry({ id: "lang", title: LONG_TITLE })],
      },
    });
    await page.locator("#video-link").fill("https://example.com/watch");
    await page.keyboard.press("Enter");
    await expect(page.locator(".preview")).toBeVisible();
    for (const index of [0, 1, 2, 3]) {
      await page.locator(".nav-item").nth(index).click();
      await expectNoHorizontalOverflow(page);
    }
  });
}

test("reduzierte Bewegung stoppt jede Animation", async ({ page }) => {
  await openApp(page);
  expect(await countAnimations(page)).toBeGreaterThan(0);
  await page.getByRole("button", { name: /^Settings/ }).click();
  await page.getByRole("switch", { name: "Reduce motion" }).click();
  await page.getByRole("button", { name: /^Download/ }).click();
  expect(await countAnimations(page)).toBe(0);
});

test("die Systemeinstellung für weniger Bewegung wird beachtet", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openApp(page, { library: { queue: EXAMPLE_QUEUE, completed: [] } });
  expect(await countAnimations(page)).toBe(0);
  await page.getByRole("button", { name: /^Queue/ }).click();
  expect(await countAnimations(page)).toBe(0);
  // Ein stehen gebliebener Lichtreflex sähe wie ein Fehler aus.
  const shine = await page
    .locator(".progress-bar__fill")
    .first()
    .evaluate((bar) => getComputedStyle(bar, "::after").display);
  expect(shine).toBe("none");
});

test("die Schriftgröße skaliert die ganze Oberfläche", async ({ page }) => {
  await openApp(page);
  await page.getByRole("button", { name: /^Settings/ }).click();
  const sidebar = page.locator(".sidebar");
  const widthBefore = (await sidebar.boundingBox())?.width ?? 0;
  await page.getByRole("button", { name: "Large" }).click();
  expect((await sidebar.boundingBox())?.width).toBeCloseTo((widthBefore / 16) * 19, 0);
});

test("die Schriften kommen aus der App und nicht aus dem Internet", async ({ page }) => {
  const foreignRequests: string[] = [];
  page.on("request", (request) => {
    const { hostname, protocol } = new URL(request.url());
    if (protocol.startsWith("http") && hostname !== "localhost")
      foreignRequests.push(request.url());
  });
  await openApp(page);
  await page.evaluate(() => document.fonts.ready);
  const loadedFonts = await page.evaluate(() =>
    [...document.fonts].filter(({ status }) => status === "loaded").map(({ family }) => family),
  );
  expect(loadedFonts.join()).toContain("Outfit");
  expect(loadedFonts.join()).toContain("JetBrains Mono");
  expect(foreignRequests).toEqual([]);
});
