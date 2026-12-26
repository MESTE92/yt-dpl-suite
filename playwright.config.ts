import { defineConfig, devices } from "@playwright/test";

/** WebKit entspricht der App auf Mac und Linux, Chromium der App auf Windows. */
export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [["list"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: "http://localhost:1420",
    viewport: { width: 1100, height: 760 },
    trace: "retain-on-failure",
  },
  projects: [
    { name: "chromium", use: { browserName: "chromium" } },
    {
      name: "webkit",
      use: { ...devices["Desktop Safari"], viewport: { width: 1100, height: 760 } },
    },
  ],
  webServer: [
    {
      command: "npm run dev",
      url: "http://localhost:1420",
      reuseExistingServer: !process.env.CI,
    },
    {
      // Das fertige Paket, so wie es später in der App steckt.
      command: "npm run build && npm run preview -- --port 1421 --strictPort",
      url: "http://localhost:1421",
      reuseExistingServer: false,
    },
  ],
});
