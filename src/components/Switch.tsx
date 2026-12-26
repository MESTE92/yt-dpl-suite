interface SwitchProps {
  label: string;
  hint: string;
  isOn: boolean;
  onToggle(isOn: boolean): void;
}

/** Zeile mit Beschriftung, Erklärung und Ein/Aus-Schalter. */
export function Switch({ label, hint, isOn, onToggle }: SwitchProps) {
  return (
    <div className="setting-row setting-row--single-line">
      <div className="setting-row__text">
        <div className="setting-row__title">{label}</div>
        <div className="setting-row__hint">{hint}</div>
      </div>
      <button
        type="button"
        role="switch"
        className="switch"
        aria-checked={isOn}
        aria-label={label}
        onClick={() => onToggle(!isOn)}
      />
    </div>
  );
}
