import type { AudioPreset, DownloadFormat, Settings, VideoPreset } from "../backend/types";

export const VIDEO_PRESETS: VideoPreset[] = ["best", "1080p", "720p"];
export const AUDIO_PRESETS: AudioPreset[] = ["mp3", "opus", "m4a"];

/** Presets, die zum gewählten Modus passen. */
export function presetsForMode(settings: Settings): (VideoPreset | AudioPreset)[] {
  return settings.downloadMode === "video" ? VIDEO_PRESETS : AUDIO_PRESETS;
}

/** Aktuell gewähltes Format aus Modus und Preset. */
export function selectedFormat({ downloadMode, presets }: Settings): DownloadFormat {
  return downloadMode === "video"
    ? { mode: "video", preset: presets.video }
    : { mode: "audio", preset: presets.audio };
}

/** Merkt sich ein Preset, ohne die Wahl im anderen Modus zu verlieren. */
export function changePreset(
  settings: Settings,
  preset: VideoPreset | AudioPreset,
): Pick<Settings, "presets"> {
  return { presets: { ...settings.presets, [settings.downloadMode]: preset } };
}

/** Dateiendung zum gewählten Format. */
export function fileExtension(format: DownloadFormat): string {
  return format.mode === "video" ? ".mp4" : `.${format.preset}`;
}
