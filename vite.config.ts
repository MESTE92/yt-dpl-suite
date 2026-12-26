import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    // Ältestes unterstütztes System ist macOS 12 mit aktuellem Safari 16.
    target: ["es2022", "safari16"],
    // Schriften nie als data:-Adresse einbetten, die Sicherheitsregeln verbieten das.
    assetsInlineLimit: 0,
  },
  test: {
    environment: "jsdom",
    include: ["tests/unit/**/*.test.{ts,tsx}"],
    setupFiles: ["tests/unit/setup.ts"],
    coverage: { include: ["src/**"], exclude: ["src/main.tsx"] },
  },
});
