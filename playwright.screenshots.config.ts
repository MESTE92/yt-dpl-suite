import { defineConfig, devices } from "@playwright/test";
import baseConfig from "./playwright.config";

/** Erzeugt die Bilder für die README in `docs/images`. */
export default defineConfig({
  ...baseConfig,
  testDir: "tests/screenshots",
  projects: [
    {
      name: "screenshots",
      use: {
        ...devices["Desktop Safari"],
        viewport: { width: 1100, height: 760 },
        deviceScaleFactor: 2,
      },
    },
  ],
});
