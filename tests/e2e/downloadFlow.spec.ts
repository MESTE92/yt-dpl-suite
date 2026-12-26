import { expect, test } from "@playwright/test";
import { openApp } from "../support/openApp";

test("vom Link bis zum fertigen Download", async ({ page }) => {
  await openApp(page, { progressPerTick: 15 });
  await page.getByLabel("Video URL").fill("https://example.com/watch");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("region", { name: "Preview" })).toBeVisible();
  await page.getByLabel("Save as").fill("Mein Video");
  await page.getByRole("button", { name: "1080p" }).click();
  await page.locator(".preview").getByRole("button", { name: "Download" }).click();

  await expect(page.getByRole("heading", { name: "Queue" })).toBeVisible();
  await expect(page.getByRole("progressbar", { name: "Mein Video" })).toBeVisible();
  await expect(page.getByText("Nothing is downloading right now.")).toBeVisible();
  await expect(page.getByRole("status")).toContainText("Download finished — Mein Video");

  await page.getByRole("button", { name: /^Completed/ }).click();
  await page.getByRole("button", { name: "Play: Mein Video" }).click();
  await expect(page.getByRole("status")).toContainText("Opening file");
});

test("ein Fehler lässt sich beheben, ohne von vorn zu beginnen", async ({ page }) => {
  await openApp(page);
  const link = page.getByLabel("Video URL");
  await link.fill("example");
  await link.press("Enter");
  await expect(page.getByRole("alert")).toContainText("does not look like a link");
  await expect(link).toBeFocused();
  await link.fill("https://example.com/watch");
  await expect(page.getByRole("alert")).toBeEmpty();
  await link.press("Enter");
  await expect(page.getByRole("region", { name: "Preview" })).toBeVisible();
});

test("nur mit der Tastatur bedienbar", async ({ page, browserName }) => {
  // WebKit springt mit Tab nur zu Textfeldern, mit Alt+Tab zu allem.
  const tab = browserName === "webkit" ? "Alt+Tab" : "Tab";
  await openApp(page);
  const link = page.getByLabel("Video URL");
  for (let step = 0; step < 20 && !(await link.evaluate((e) => e === document.activeElement));) {
    await page.keyboard.press(tab);
    step += 1;
  }
  await expect(link).toBeFocused();
  await page.keyboard.type("https://example.com/watch");
  await page.keyboard.press("Enter");
  const start = page.locator(".preview").getByRole("button", { name: "Download" });
  await expect(start).toBeVisible();
  for (let step = 0; step < 20 && !(await start.evaluate((e) => e === document.activeElement));) {
    await page.keyboard.press(tab);
    step += 1;
  }
  await page.keyboard.press("Enter");
  // Der Fokus darf nach dem Seitenwechsel nicht verloren gehen.
  await expect(page.getByRole("heading", { name: "Queue" })).toBeFocused();
});
