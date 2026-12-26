interface ProgressBarProps {
  label: string;
  percent: number;
  state: "active" | "paused" | "failed";
}

/** Fortschrittsbalken. Der Lichtreflex läuft nur bei aktiven Downloads. */
export function ProgressBar({ label, percent, state }: ProgressBarProps) {
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(percent)}
      className="progress-bar"
      data-state={state}
    >
      <div className="progress-bar__fill" style={{ width: `${percent}%` }} />
    </div>
  );
}
