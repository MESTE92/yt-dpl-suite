import { useEffect } from "react";
import type { Settings } from "../backend/types";

/** Überträgt Sprache, Farbe und Barrierefreiheit auf das ganze Dokument. */
export function useDocumentAppearance(settings: Settings) {
  useEffect(() => {
    const root = document.documentElement;
    root.lang = settings.language;
    root.dataset.accent = settings.accentColor;
    root.dataset.textSize = settings.textSize;
    root.dataset.contrast = settings.highContrast ? "high" : "normal";
    root.dataset.motion = settings.reducedMotion ? "reduced" : "normal";
  }, [settings]);
}
