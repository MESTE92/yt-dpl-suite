export interface SegmentOption<Value extends string> {
  value: Value;
  label: string;
  accessibleLabel?: string;
}

interface SegmentedControlProps<Value extends string> {
  label: string;
  options: SegmentOption<Value>[];
  selected: Value;
  size?: "large" | "medium" | "small";
  onSelect(value: Value): void;
}

/** Umschalter, bei dem genau eine Option aktiv ist. */
export function SegmentedControl<Value extends string>({
  label,
  options,
  selected,
  size = "medium",
  onSelect,
}: SegmentedControlProps<Value>) {
  return (
    <div role="group" aria-label={label} className={`segments segments--${size}`}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className="segments__option"
          aria-pressed={option.value === selected}
          aria-label={option.accessibleLabel}
          onClick={() => onSelect(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
