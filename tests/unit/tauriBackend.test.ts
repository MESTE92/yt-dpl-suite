import { mockIPC, mockWindows, clearMocks } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { readFileSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauriBackend } from "../../src/backend/tauriBackend";
import type { Settings } from "../../src/backend/types";

afterEach(clearMocks);

describe("Verbindung zum Rust-Teil", () => {
  it("ruft nur Befehle auf, die im Rust-Teil freigegeben sind", async () => {
    const calledCommands: string[] = [];
    mockIPC((command) => void calledCommands.push(command));
    const { subscribe, minimizeWindow, toggleMaximizeWindow, closeWindow, ...commands } =
      tauriBackend;
    void [subscribe, minimizeWindow, toggleMaximizeWindow, closeWindow];
    for (const command of Object.values(commands) as ((value: never) => unknown)[]) {
      await command("x" as never);
    }

    const buildScript = readFileSync("src-tauri/build.rs", "utf8");
    const declaredCommands = [...buildScript.matchAll(/"([a-z_]+)"/g)].map(([, name]) => name);
    expect(calledCommands.sort()).toEqual(declaredCommands.sort());
  });

  it("übergibt Werte unter den Namen, die Rust erwartet", async () => {
    const calls: [string, unknown][] = [];
    mockIPC((command, values) => void calls.push([command, values]));
    await tauriBackend.fetchVideoInfo("https://example.com");
    await tauriBackend.pauseDownload("7");
    await tauriBackend.saveSettings({ language: "de" } as Settings);
    await tauriBackend.openToolWebsite("deno");
    expect(calls).toEqual([
      ["fetch_video_info", { link: "https://example.com" }],
      ["pause_download", { id: "7" }],
      ["save_settings", { settings: { language: "de" } }],
      ["open_tool_website", { tool: "deno" }],
    ]);
  });

  it("leitet Nachrichten an die passende Stelle weiter", async () => {
    mockWindows("main");
    mockIPC(() => undefined, { shouldMockEvents: true });
    const handlers = {
      onLibraryChanged: vi.fn(),
      onDownloadProgressed: vi.fn(),
      onDownloadFinished: vi.fn(),
      onToolsChanged: vi.fn(),
      onToolUpdated: vi.fn(),
    };
    const stop = await tauriBackend.subscribe(handlers);
    const messages = [
      ["library-changed", handlers.onLibraryChanged],
      ["download-progressed", handlers.onDownloadProgressed],
      ["download-finished", handlers.onDownloadFinished],
      ["tools-changed", handlers.onToolsChanged],
      ["tool-updated", handlers.onToolUpdated],
    ] as const;
    for (const [name, handler] of messages) {
      await emit(name, `Inhalt von ${name}`);
      expect(handler).toHaveBeenCalledExactlyOnceWith(`Inhalt von ${name}`);
    }
    stop();
  });
});
