import type { Page } from "@playwright/test";
import type { DemoOptions } from "../../src/backend/demoBackend";

/** Öffnet die App im Browser mit vorbereiteten Beispieldaten. */
export async function openApp(page: Page, options: DemoOptions = {}) {
  await page.addInitScript(
    (demoOptions) => {
      (window as { demoOptions?: object }).demoOptions = demoOptions;
    },
    { responseDelay: 50, progressPerTick: 0, ...options },
  );
  await page.goto("/");
  await page.getByRole("heading", { level: 1 }).waitFor();
}
