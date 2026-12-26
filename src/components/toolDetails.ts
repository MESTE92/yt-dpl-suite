import type { ToolId } from "../backend/types";

/** Eigennamen und Lizenzen der Hilfsprogramme, in jeder Sprache gleich. */
export const TOOL_DETAILS: Record<ToolId, { name: string; license: string }> = {
  ytDlp: { name: "yt-dlp", license: "Unlicense" },
  ffmpeg: { name: "ffmpeg", license: "GPL 3.0" },
  deno: { name: "Deno", license: "MIT" },
};
