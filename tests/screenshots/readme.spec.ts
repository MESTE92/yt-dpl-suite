import { test, type Page } from "@playwright/test";
import type { DemoOptions } from "../../src/backend/demoBackend";
import type { Settings } from "../../src/backend/types";
import { completedEntry, queueEntry, toolStatus } from "../support/demoData";
import { openApp } from "../support/openApp";

const THUMBNAIL_URL = "https://bilder.example/vorschau.svg";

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

type PhotoName =
  "preview" | "audioOnly" | "queue" | "completed" | "settings" | "highContrast" | "setup";

interface PhotoTexts {
  videoLink: string;
  videoTitle: string;
  channel: string;
  queue: [string, string, string, string];
  completed: [string, string, string];
  files: Record<PhotoName, string>;
}

/** Erfundene Titel und Bildnamen je Sprache der README. */
const PHOTO_TEXTS: Record<Settings["language"], PhotoTexts> = {
  de: {
    videoLink: "https://video.example/watch?v=nordlichter",
    videoTitle: "Nordlichter über Tromsø – eine Nacht in Zeitraffer",
    channel: "Polarlicht-Tagebuch",
    queue: [
      "Meeresrauschen bei Nacht.mp4",
      "Synthwave für lange Fahrten.mp3",
      "Hüttenabend im Schnee.mp4",
      "Stadtspaziergang im Regen.mp4",
    ],
    completed: [
      "Waldmorgen in Zeitlupe.mp4",
      "Klavierskizzen.mp3",
      "Geschichten am Lagerfeuer.opus",
    ],
    files: {
      preview: "vorschau",
      audioOnly: "nur-audio",
      queue: "warteschlange",
      completed: "abgeschlossen",
      settings: "einstellungen",
      highContrast: "hoher-kontrast",
      setup: "einrichtung",
    },
  },
  en: {
    videoLink: "https://video.example/watch?v=northern-lights",
    videoTitle: "Northern Lights over Tromsø – a Night in Time-Lapse",
    channel: "Aurora Diary",
    queue: [
      "Ocean Waves at Night.mp4",
      "Synthwave for Long Drives.mp3",
      "Snowy Cabin Evening.mp4",
      "City Walk in the Rain.mp4",
    ],
    completed: ["Forest Morning in Slow Motion.mp4", "Piano Sketches.mp3", "Campfire Stories.opus"],
    files: {
      preview: "en/preview",
      audioOnly: "en/audio-only",
      queue: "en/queue",
      completed: "en/completed",
      settings: "en/settings",
      highContrast: "en/high-contrast",
      setup: "en/setup",
    },
  },
};

/** Baut Warteschlange und fertige Downloads mit Titeln in der gewählten Sprache. */
function createLibrary({ queue, completed }: PhotoTexts) {
  return {
    queue: [
      queueEntry({ id: "a", title: queue[0], percent: 63 }),
      queueEntry({
        id: "b",
        title: queue[1],
        format: { mode: "audio", preset: "mp3" },
        percent: 28,
      }),
      queueEntry({ id: "c", title: queue[2], status: "waiting", percent: 0 }),
      queueEntry({
        id: "d",
        title: queue[3],
        status: "failed",
        percent: 37,
        failure: "connectionLost",
      }),
    ],
    completed: [
      completedEntry({
        id: "e",
        title: completed[0],
        format: { mode: "video", preset: "best" },
        sizeBytes: 1_420_000_000,
      }),
      completedEntry({ id: "f", title: completed[1], sizeBytes: 86_000_000 }),
      completedEntry({
        id: "g",
        title: completed[2],
        format: { mode: "audio", preset: "opus" },
        sizeBytes: 41_300_000,
      }),
    ],
  };
}

/** Öffnet die App ohne Bewegung, damit jedes Bild gleich aussieht. */
async function openForPhoto(
  page: Page,
  language: Settings["language"],
  settings: Partial<Settings> = {},
  options: DemoOptions = {},
) {
  const texts = PHOTO_TEXTS[language];
  await page.route(THUMBNAIL_URL, (route) =>
    route.fulfill({ contentType: "image/svg+xml", body: THUMBNAIL }),
  );
  await openApp(page, {
    library: createLibrary(texts),
    settings: { language, reducedMotion: true, ...settings },
    videoInfo: {
      title: texts.videoTitle,
      channel: texts.channel,
      durationSeconds: 754,
      thumbnailUrl: THUMBNAIL_URL,
      suggestedFileName: texts.videoTitle,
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

for (const language of ["de", "en"] as const) {
  const { files, videoLink } = PHOTO_TEXTS[language];

  test.describe(language, () => {
    test("Vorschau", async ({ page }) => {
      await openForPhoto(page, language);
      await page.locator("#video-link").fill(videoLink);
      await page.keyboard.press("Enter");
      const thumbnail = page.locator(".preview img");
      await thumbnail.evaluate((image: HTMLImageElement) => image.decode());
      await takePhoto(page, files.preview);
    });

    test("Leerzustand mit Schallplatte", async ({ page }) => {
      await openForPhoto(page, language, { downloadMode: "audio", accentColor: "sky" });
      await takePhoto(page, files.audioOnly);
    });

    test("Warteschlange", async ({ page }) => {
      await openForPhoto(page, language);
      await page.locator(".nav-item").nth(1).click();
      await takePhoto(page, files.queue);
    });

    test("Abgeschlossen", async ({ page }) => {
      await openForPhoto(page, language, { accentColor: "lavender" });
      await page.locator(".nav-item").nth(2).click();
      await takePhoto(page, files.completed);
    });

    test("Einstellungen", async ({ page }) => {
      await openForPhoto(page, language, { accentColor: "mint" });
      await page.locator(".nav-item").nth(3).click();
      await takePhoto(page, files.settings);
    });

    test("Hoher Kontrast", async ({ page }) => {
      await openForPhoto(page, language, { highContrast: true, accentColor: "amber" });
      await page.locator(".nav-item").nth(1).click();
      await takePhoto(page, files.highContrast);
    });

    test("Einrichtung", async ({ page }) => {
      const tools = [
        toolStatus("ytDlp"),
        toolStatus("ffmpeg", { phase: "downloading", percent: 64 }),
        toolStatus("deno", { phase: "downloading", percent: 38 }),
      ];
      await openForPhoto(page, language, {}, { tools });
      await takePhoto(page, files.setup);
    });
  });
}
