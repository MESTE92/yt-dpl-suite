import { describe, expect, it } from "vitest";
import { de } from "../../src/i18n/de";
import { en } from "../../src/i18n/en";
import {
  fillText,
  formatDownloadFormat,
  formatDuration,
  formatFileSize,
  shortenHomeFolder,
} from "../../src/i18n/format";

describe("fillText", () => {
  it("ersetzt alle Platzhalter", () => {
    expect(fillText("{count} von {total}", { count: 2, total: 5 })).toBe("2 von 5");
  });
  it("lässt unbekannte Platzhalter stehen", () => {
    expect(fillText("{unknown}", {})).toBe("{unknown}");
  });
  it("deutet Sonderzeichen und Klammern in Titeln nicht um", () => {
    expect(fillText("Fertig: {title}", { title: "$& {title} $1" })).toBe("Fertig: $& {title} $1");
  });
});

describe("formatDuration", () => {
  it.each([
    [0, "0:00"],
    [5, "0:05"],
    [185, "3:05"],
    [3600, "1:00:00"],
    [7457, "2:04:17"],
    [59.9, "0:59"],
  ])("zeigt %s Sekunden als %s", (seconds, expected) => {
    expect(formatDuration(seconds)).toBe(expected);
  });
});

describe("formatFileSize", () => {
  it.each([
    [999, "en", "999 B"],
    [1500, "en", "1.5 KB"],
    [142_000_000, "en", "142 MB"],
    [1_420_000_000, "en", "1.4 GB"],
    [1_420_000_000, "de", "1,4 GB"],
  ] as const)("zeigt %s Bytes (%s) als %s", (bytes, language, expected) => {
    expect(formatFileSize(bytes, language)).toBe(expected);
  });
  it("rundet nie auf 1000 einer kleineren Einheit", () => {
    expect(formatFileSize(999_999, "en")).toBe("1 MB");
  });
});

describe("formatDownloadFormat", () => {
  it("nennt Modus und Preset in der gewählten Sprache", () => {
    expect(formatDownloadFormat({ mode: "video", preset: "best" }, de)).toBe("Video · Beste");
    expect(formatDownloadFormat({ mode: "audio", preset: "mp3" }, en)).toBe("Audio · MP3");
  });
});

describe("shortenHomeFolder", () => {
  it.each([
    ["/Users/anna/Downloads", "/Users/anna", "~/Downloads"],
    ["/Users/anna", "/Users/anna", "~"],
    ["C:\\Users\\anna\\Videos", "C:\\Users\\anna", "~\\Videos"],
    ["/Users/anna2/Downloads", "/Users/anna", "/Users/anna2/Downloads"],
    ["/Volumes/Extern", "/Users/anna", "/Volumes/Extern"],
    ["/Downloads", "", "/Downloads"],
  ])("%s mit Heimordner %s wird %s", (path, home, expected) => {
    expect(shortenHomeFolder(path, home)).toBe(expected);
  });
});
