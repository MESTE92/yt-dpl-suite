import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import type { AppSnapshot } from "../../src/backend/types";
import { EXAMPLE_COMPLETED, EXAMPLE_QUEUE, toolStatus } from "../support/demoData";

const { csp } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")).app.security;
const contentSecurityPolicy = Object.entries(csp)
  .map(([directive, sources]) => `${directive} ${sources}`)
  .join("; ");

const settings: AppSnapshot["settings"] = {
  language: "en",
  downloadMode: "video",
  presets: { video: "best", audio: "mp3" },
  textSize: "medium",
  accentColor: "coral",
  highContrast: false,
  reducedMotion: false,
  downloadFolder: "/Users/demo/Downloads",
};
const snapshot: AppSnapshot = {
  settings,
  defaultSettings: settings,
  library: { queue: EXAMPLE_QUEUE, completed: EXAMPLE_COMPLETED },
  tools: [toolStatus("ytDlp"), toolStatus("ffmpeg"), toolStatus("deno")],
  homeFolder: "/Users/demo",
};

test("das gebaute Programm hält die eigenen Inhaltsregeln ein", async ({ page }) => {
  const problems: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") problems.push(message.text());
  });
  page.on("pageerror", (error) => problems.push(error.message));
  // Setzt die Regeln aus der Tauri-Konfiguration, sonst gelten sie nur in der App.
  await page.route("http://localhost:1421/", async (route) => {
    const response = await route.fetch();
    await route.fulfill({
      response,
      headers: { ...response.headers(), "content-security-policy": contentSecurityPolicy },
    });
  });
  await page.addInitScript((appSnapshot) => {
    const answers: Record<string, unknown> = { load_app_snapshot: appSnapshot };
    Object.assign(window, {
      __TAURI_INTERNALS__: {
        invoke: async (command: string) => answers[command] ?? null,
        transformCallback: () => 1,
        metadata: {
          currentWindow: { label: "main" },
          currentWebview: { label: "main", windowLabel: "main" },
        },
      },
    });
  }, snapshot);

  await page.goto("http://localhost:1421/");
  for (const name of [/^Queue/, /^Completed/, /^Settings/, /^Download/]) {
    await page.getByRole("button", { name }).click();
  }
  await page.getByRole("button", { name: /^Queue/ }).click();
  const progress = page.getByRole("progressbar", { name: "Ocean Waves at Night" });
  const [track, fill] = [await progress.boundingBox(), await progress.locator("div").boundingBox()];
  expect((fill?.width ?? 0) / (track?.width ?? 1)).toBeCloseTo(0.63, 1);
  const countLoadedFonts = () =>
    page.evaluate(() => [...document.fonts].filter(({ status }) => status === "loaded").length);
  await expect.poll(countLoadedFonts).toBeGreaterThan(0);
  expect(problems).toEqual([]);

  // Gegenprobe: Ein eingeschleustes Skript darf nicht laufen.
  await page.evaluate(() => {
    const script = document.createElement("script");
    script.textContent = "window.injected = true";
    document.body.append(script);
  });
  expect(await page.evaluate(() => "injected" in window)).toBe(false);
});
