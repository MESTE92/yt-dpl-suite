import type { DownloadFormat, Language } from "../backend/types";
import type { Translation } from "./en";

const BYTES_PER_UNIT = 1000;
const SIZE_UNITS = ["B", "KB", "MB", "GB", "TB"];

/** Ersetzt Platzhalter wie `{title}` durch Werte. */
export function fillText(template: string, values: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    String(values[name] ?? placeholder),
  );
}

/** Zeigt Sekunden als `2:04:17` oder `3:05`. */
export function formatDuration(totalSeconds: number): string {
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = String(Math.floor(totalSeconds % 60)).padStart(2, "0");
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${seconds}`
    : `${minutes}:${seconds}`;
}

/** Zeigt Bytes gut lesbar, zum Beispiel `1,4 GB`. */
export function formatFileSize(bytes: number, language: Language): string {
  let value = bytes;
  let unitIndex = 0;
  // Gerundet wird mitgedacht, sonst stünde dort „1000 KB“ statt „1 MB“.
  while (Math.round(value) >= BYTES_PER_UNIT && unitIndex < SIZE_UNITS.length - 1) {
    value /= BYTES_PER_UNIT;
    unitIndex += 1;
  }
  const maximumFractionDigits = value < 10 && unitIndex > 0 ? 1 : 0;
  const number = new Intl.NumberFormat(language, { maximumFractionDigits }).format(value);
  return `${number} ${SIZE_UNITS[unitIndex]}`;
}

/** Beschreibt ein Format, zum Beispiel `Video · 1080p`. */
export function formatDownloadFormat(format: DownloadFormat, text: Translation): string {
  return `${text.formats[format.mode]} · ${text.presets[format.preset].label}`;
}

/** Kürzt den persönlichen Ordner zu `~`. */
export function shortenHomeFolder(path: string, homeFolder: string): string {
  if (homeFolder === "" || !path.startsWith(homeFolder)) return path;
  const remainingPath = path.slice(homeFolder.length);
  // „/Users/anna2“ liegt nicht in „/Users/anna“.
  return /^([/\\]|$)/.test(remainingPath) ? `~${remainingPath}` : path;
}
