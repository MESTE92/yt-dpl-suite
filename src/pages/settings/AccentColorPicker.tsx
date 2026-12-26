import { Check } from "lucide-react";
import type { AccentColor, Settings } from "../../backend/types";
import { useTranslation } from "../../i18n/TranslationContext";

const ACCENT_COLORS: AccentColor[] = ["coral", "amber", "sky", "lavender", "rose", "mint", "pink"];

interface AccentColorPickerProps {
  selected: AccentColor;
  onChange(changes: Partial<Settings>): void;
}

/** Sieben runde Farbfelder, das gewählte trägt Ring und Häkchen. */
export function AccentColorPicker({ selected, onChange }: AccentColorPickerProps) {
  const text = useTranslation();
  return (
    <div role="group" aria-label={text.settings.accentColor} className="swatches">
      {ACCENT_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          className="swatch"
          aria-pressed={color === selected}
          aria-label={text.accentColors[color]}
          title={text.accentColors[color]}
          onClick={() => onChange({ accentColor: color })}
        >
          <span aria-hidden="true" className="swatch__dot" data-color={color}>
            {color === selected && <Check />}
          </span>
        </button>
      ))}
    </div>
  );
}
