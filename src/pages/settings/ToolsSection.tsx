import type { ToolId, ToolStatus } from "../../backend/types";
import { Button } from "../../components/Button";
import { TOOL_DETAILS } from "../../components/toolDetails";
import type { Translation } from "../../i18n/en";
import { useTranslation } from "../../i18n/TranslationContext";

interface ToolsSectionProps {
  tools: ToolStatus[];
  onCheckForUpdates(): void;
  onOpenWebsite(tool: ToolId): void;
}

/** Versionen, Herkunft und Update-Stand der Hilfsprogramme. */
export function ToolsSection({ tools, onCheckForUpdates, onOpenWebsite }: ToolsSectionProps) {
  const text = useTranslation();
  const isChecking = tools.some(({ updateState }) => updateState === "checking");
  return (
    <>
      <h2 id="tools-title">{text.tools.title}</h2>
      <section aria-labelledby="tools-title" className="card settings-card">
        <div aria-live="polite">
          {tools.map((status) => (
            <div key={status.tool} className="setting-row">
              <div className="setting-row__text">
                <div className="setting-row__title">{TOOL_DETAILS[status.tool].name}</div>
                <div className="setting-row__hint">{describeTool(status, text)}</div>
              </div>
            </div>
          ))}
        </div>
        <div className="setting-row setting-row--end">
          <Button
            variant="subtle"
            size="small"
            aria-disabled={isChecking}
            onClick={() => !isChecking && onCheckForUpdates()}
          >
            {text.tools.checkForUpdates}
          </Button>
        </div>
      </section>

      <h2 id="about-title">{text.about.title}</h2>
      <section aria-labelledby="about-title" className="card settings-card">
        <p className="about__intro">{text.about.intro}</p>
        {tools.map(({ tool }) => (
          <div key={tool} className="setting-row">
            <div className="setting-row__text">
              <div className="setting-row__title">{TOOL_DETAILS[tool].name}</div>
              <div className="setting-row__hint">
                {text.about.license}: {TOOL_DETAILS[tool].license}
              </div>
            </div>
            <Button
              size="small"
              aria-label={`${text.about.website}: ${TOOL_DETAILS[tool].name}`}
              onClick={() => onOpenWebsite(tool)}
            >
              {text.about.website}
            </Button>
          </div>
        ))}
      </section>
    </>
  );
}

/** Fasst Version, Stand und Herkunft in einer Zeile zusammen. */
function describeTool(status: ToolStatus, text: Translation): string {
  if (status.phase !== "ready") return text.setup.phases[status.phase];
  return [
    status.version && `${text.tools.version} ${status.version}`,
    text.tools.updateStates[status.updateState],
    status.origin && text.tools[status.origin],
  ]
    .filter(Boolean)
    .join(" · ");
}
