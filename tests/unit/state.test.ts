import { describe, expect, it } from "vitest";
import { applyProgress, averagePercent, hasActiveDownloads } from "../../src/app/libraryState";
import { needsSetup } from "../../src/app/setupState";
import { areSettingsEqual } from "../../src/app/useSettings";
import { toErrorCode } from "../../src/backend/errors";
import type { Settings } from "../../src/backend/types";
import { changePreset, fileExtension, selectedFormat } from "../../src/components/presetOptions";
import { queueEntry, toolStatus } from "../support/demoData";

const settings: Settings = {
  language: "de",
  downloadMode: "video",
  presets: { video: "720p", audio: "opus" },
  textSize: "medium",
  accentColor: "coral",
  highContrast: false,
  reducedMotion: false,
  downloadFolder: "/tmp",
};

describe("Fortschritt in der Liste", () => {
  const library = { queue: [queueEntry({ id: "a" }), queueEntry({ id: "b" })], completed: [] };

  it("ändert nur den passenden Eintrag", () => {
    const changed = applyProgress(library, { id: "b", percent: 80, isFinishing: true });
    expect(changed.queue.map(({ percent }) => percent)).toEqual([42, 80]);
    expect(changed.queue[1]?.isFinishing).toBe(true);
  });
  it("ignoriert Meldungen zu bereits entfernten Downloads", () => {
    const changed = applyProgress(library, { id: "weg", percent: 80, isFinishing: false });
    expect(changed.queue).toEqual(library.queue);
  });
  it("berechnet den Durchschnitt, auch ohne Einträge", () => {
    expect(averagePercent([])).toBe(0);
    expect(averagePercent([queueEntry({ percent: 20 }), queueEntry({ percent: 60 })])).toBe(40);
  });
  it("zählt wartende Downloads als aktiv, pausierte nicht", () => {
    expect(hasActiveDownloads([queueEntry({ status: "waiting" })])).toBe(true);
    expect(hasActiveDownloads([queueEntry({ status: "paused" })])).toBe(false);
  });
});

describe("Einrichtung", () => {
  const ready = toolStatus("ytDlp");

  it("erscheint beim Laden und bei Fehlern", () => {
    expect(needsSetup(false, [ready, toolStatus("deno", { phase: "downloading" })])).toBe(true);
    expect(needsSetup(false, [ready, toolStatus("deno", { phase: "failed" })])).toBe(true);
  });
  it("blitzt bei der kurzen Prüfung am Start nicht auf", () => {
    expect(needsSetup(false, [toolStatus("ytDlp", { phase: "checking" })])).toBe(false);
  });
  it("bleibt zwischen zwei Schritten stehen und endet erst mit dem letzten", () => {
    expect(needsSetup(true, [ready, toolStatus("deno", { phase: "checking" })])).toBe(true);
    expect(needsSetup(true, [ready])).toBe(false);
  });
});

describe("Einstellungen und Formate", () => {
  it("vergleicht unabhängig von der Reihenfolge der Felder", () => {
    const reordered = Object.fromEntries(Object.entries(settings).reverse()) as never as Settings;
    expect(areSettingsEqual(settings, reordered)).toBe(true);
  });
  it("erkennt geänderte Presets", () => {
    const changed = { ...settings, presets: { video: "best", audio: "opus" } as const };
    expect(areSettingsEqual(settings, changed)).toBe(false);
  });
  it("behält das Preset des anderen Modus", () => {
    expect(changePreset(settings, "best")).toEqual({ presets: { video: "best", audio: "opus" } });
  });
  it("leitet Format und Endung vom Modus ab", () => {
    expect(fileExtension(selectedFormat(settings))).toBe(".mp4");
    expect(fileExtension(selectedFormat({ ...settings, downloadMode: "audio" }))).toBe(".opus");
  });
});

describe("toErrorCode", () => {
  it("übernimmt bekannte Codes und fängt alles andere ab", () => {
    expect(toErrorCode("diskFull")).toBe("diskFull");
    for (const strange of ["constructor", new Error("x"), undefined, { code: "diskFull" }]) {
      expect(toErrorCode(strange)).toBe("unknown");
    }
  });
});
