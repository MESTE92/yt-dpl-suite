import { useEffect, useRef, type CSSProperties } from "react";
import type { DownloadMode } from "../../backend/types";

const RECORD_LAYER_COUNT = 6;
const PRISM_LAYER_COUNT = 28;
const PRISM_LAYER_DISTANCE = 1.5;
const PRISM_EDGE_SCALES = [0.94, 0.975, 0.992];
const FAST_PLAYBACK_RATE = 1.5;

interface HeroObjectProps {
  mode: DownloadMode;
  isDownloading: boolean;
}

/** Schwebendes 3D-Objekt. Es dreht sich schneller, solange etwas lädt. */
export function HeroObject({ mode, isDownloading }: HeroObjectProps) {
  const container = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const spinningParts = container.current?.querySelectorAll("[data-spin]") ?? [];
    for (const part of spinningParts) {
      // Ohne Animation (reduzierte Bewegung oder Tests) ist die Liste leer.
      for (const animation of part.getAnimations?.() ?? []) {
        animation.updatePlaybackRate(isDownloading ? FAST_PLAYBACK_RATE : 1);
      }
    }
  }, [mode, isDownloading]);

  return (
    <div key={mode} ref={container} aria-hidden="true" className="hero">
      {mode === "video" && <div className="hero__shadow" />}
      <div className="hero__floating">{mode === "video" ? <PlayPrism /> : <SpinningRecord />}</div>
    </div>
  );
}

/** Play-Symbol aus gestapelten Ebenen, die Ränder sind leicht abgeschrägt. */
function PlayPrism() {
  const layers = Array.from({ length: PRISM_LAYER_COUNT }, (_, index) => {
    const distanceToEdge = Math.min(index, PRISM_LAYER_COUNT - 1 - index);
    const depth = (index - (PRISM_LAYER_COUNT - 1) / 2) * PRISM_LAYER_DISTANCE;
    const style: CSSProperties = {
      transform: `translateZ(${depth}px) scale(${PRISM_EDGE_SCALES[distanceToEdge] ?? 1})`,
    };
    if (distanceToEdge > 0) {
      const darkness = distanceToEdge < 3 ? 12 + distanceToEdge * 8 : 36;
      style.background = `color-mix(in oklch, var(--accent), black ${darkness}%)`;
    }
    return <div key={index} className="hero__prism-layer" style={style} />;
  });
  return (
    <div className="hero__prism" data-spin>
      {layers}
    </div>
  );
}

/** Schallplatte mit Kante, drehender Rille und feststehendem Lichtreflex. */
function SpinningRecord() {
  return (
    <div className="hero__record">
      <div className="hero__record-shadow" />
      {Array.from({ length: RECORD_LAYER_COUNT }, (_, index) => (
        <div
          key={index}
          className="hero__record-edge"
          style={{ transform: `translateZ(${(index - RECORD_LAYER_COUNT) * 2}px)` }}
        />
      ))}
      <div className="hero__record-grooves" data-spin>
        <div className="hero__record-marker" />
      </div>
      <div className="hero__record-shine" />
    </div>
  );
}
