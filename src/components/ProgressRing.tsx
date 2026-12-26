const RADIUS = 9;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

interface ProgressRingProps {
  count: number;
  percent: number;
  label: string;
}

/** Ring in der Seitenleiste mit der Anzahl der Einträge in der Mitte. */
export function ProgressRing({ count, percent, label }: ProgressRingProps) {
  return (
    <span role="img" aria-label={label} className="progress-ring">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle className="progress-ring__track" cx="12" cy="12" r={RADIUS} />
        <circle
          className="progress-ring__value"
          cx="12"
          cy="12"
          r={RADIUS}
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={CIRCUMFERENCE * (1 - percent / 100)}
        />
      </svg>
      <span aria-hidden="true" className="progress-ring__count">
        {count}
      </span>
    </span>
  );
}
