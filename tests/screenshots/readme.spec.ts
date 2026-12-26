import { test, type Page } from "@playwright/test";
import type { DemoOptions } from "../../src/backend/demoBackend";
import type { Settings } from "../../src/backend/types";
import { completedEntry, queueEntry, toolStatus } from "../support/demoData";
import { openApp } from "../support/openApp";

const THUMBNAIL_URL = "https://bilder.example/vorschau.svg";
const TITLE = "Nordlichter über Tromsø – eine Nacht in Zeitraffer";

/** Selbst gezeichnetes Vorschaubild, damit keine fremden Rechte berührt sind. */
const THUMBNAIL = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 180">
  <defs>
    <linearGradient id="sky" x2="0" y2="1"><stop stop-color="#0b1030"/><stop offset="1" stop-color="#1d3b57"/></linearGradient>
    <linearGradient id="light" x2="0" y2="1"><stop stop-color="#7fd6a0" stop-opacity="0"/><stop offset=".6" stop-color="#7fd6a0" stop-opacity=".85"/><stop offset="1" stop-color="#b9a2ff" stop-opacity="0"/></linearGradient>
    <filter id="blur"><feGaussianBlur stdDeviation="7"/></filter>
  </defs>
  <rect width="320" height="180" fill="url(#sky)"/>
  <g fill="#fff"><circle cx="40" cy="25" r="1.2"/><circle cx="95" cy="14" r=".9"/><circle cx="160" cy="30" r="1"/><circle cx="230" cy="18" r="1.3"/><circle cx="285" cy="38" r=".9"/></g>
  <g fill="url(#light)" filter="url(#blur)"><path d="M10 20Q80 60 140 30T320 20V110Q240 80 160 115T10 100Z"/></g>
  <path d="M0 150L50 105L85 135L140 90L195 140L240 110L320 150V180H0Z" fill="#0a0f1c"/>
</svg>`;

const library = {
  queue: [
    queueEntry({ id: "a", title: "Meeresrauschen bei Nacht.mp4", percent: 63 }),
    queueEntry({
      id: "b",
      title: "Synthwave für lange Fahrten.mp3",
      format: { mode: "audio", preset: "mp3" },
      percent: 28,
    }),
    queueEntry({ id: "c", title: "Hüttenabend im Schnee.mp4", status: "waiting", percent: 0 }),
    queueEntry({
      id: "d",
      title: "Stadtspaziergang im Regen.mp4",
      status: "failed",
      percent: 37,
      failure: "connectionLost",
    }),
  ],
  completed: [
    completedEntry({
      id: "e",
      title: "Waldmorgen in Zeitlupe.mp4",
      format: { mode: "video", preset: "best" },
      sizeBytes: 1_420_000_000,
    }),
    completedEntry({ id: "f", title: "Klavierskizzen.mp3", sizeBytes: 86_000_000 }),
    completedEntry({
      id: "g",
      title: "Geschichten am Lagerfeuer.opus",
      format: { mode: "audio", preset: "opus" },
      sizeBytes: 41_300_000,
    }),
  ],
};

/** Öffnet die deutsche App ohne Bewegung, damit jedes Bild gleich aussieht. */
async function openForPhoto(
  page: Page,
  settings: Partial<Settings> = {},
  options: DemoOptions = {},
) {
  await page.route(THUMBNAIL_URL, (route) =>
    route.fulfill({ contentType: "image/svg+xml", body: THUMBNAIL }),
  );
  await openApp(page, {
    library,
    settings: { language: "de", reducedMotion: true, ...settings },
    videoInfo: {
      title: TITLE,
      channel: "Polarlicht-Tagebuch",
      durationSeconds: 754,
      thumbnailUrl: THUMBNAIL_URL,
      suggestedFileName: TITLE,
    },
    ...options,
  });
  await page.evaluate(() => document.fonts.ready);
}

/** Fotografiert das Fenster ohne Fokusrahmen und mit durchsichtigen Ecken. */
async function takePhoto(page: Page, name: string) {
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.screenshot({ path: `docs/images/${name}.png`, omitBackground: true });
}

test("Vorschau", async ({ page }) => {
  await openForPhoto(page);
  await page.locator("#video-link").fill("https://video.example/watch?v=nordlichter");
  await page.keyboard.press("Enter");
  const thumbnail = page.locator(".preview img");
  await thumbnail.evaluate((image: HTMLImageElement) => image.decode());
  await takePhoto(page, "vorschau");
});

test("Leerzustand mit Schallplatte", async ({ page }) => {
  await openForPhoto(page, { downloadMode: "audio", accentColor: "sky" });
  await takePhoto(page, "nur-audio");
});

test("Warteschlange", async ({ page }) => {
  await openForPhoto(page);
  await page.locator(".nav-item").nth(1).click();
  await takePhoto(page, "warteschlange");
});

test("Abgeschlossen", async ({ page }) => {
  await openForPhoto(page, { accentColor: "lavender" });
  await page.locator(".nav-item").nth(2).click();
  await takePhoto(page, "abgeschlossen");
});

test("Einstellungen", async ({ page }) => {
  await openForPhoto(page, { accentColor: "mint" });
  await page.locator(".nav-item").nth(3).click();
  await takePhoto(page, "einstellungen");
});

test("Hoher Kontrast", async ({ page }) => {
  await openForPhoto(page, { highContrast: true, accentColor: "amber" });
  await page.locator(".nav-item").nth(1).click();
  await takePhoto(page, "hoher-kontrast");
});

test("Einrichtung", async ({ page }) => {
  const tools = [
    toolStatus("ytDlp"),
    toolStatus("ffmpeg", { phase: "downloading", percent: 64 }),
    toolStatus("deno", { phase: "downloading", percent: 38 }),
  ];
  await openForPhoto(page, {}, { tools });
  await takePhoto(page, "einrichtung");
});
