import type { ToolStatus } from "../../backend/types";
import { Alert } from "../../components/Alert";
import { Button } from "../../components/Button";
import { ProgressBar } from "../../components/ProgressBar";
import { TOOL_DETAILS } from "../../components/toolDetails";
import { useTranslation } from "../../i18n/TranslationContext";

interface SetupPageProps {
  tools: ToolStatus[];
  onRetry(): void;
}

/** Erscheint nur, solange ein Hilfsprogramm fehlt oder geladen wird. */
export function SetupPage({ tools, onRetry }: SetupPageProps) {
  const text = useTranslation();
  const failedTool = tools.find(({ phase }) => phase === "failed");
  const isStillWorking = tools.some(({ phase }) => phase === "downloading" || phase === "checking");
  const isConnectionProblem = failedTool?.failure !== "installFailed";

  return (
    <div className="page page--setup">
      <div>
        <h1 tabIndex={-1}>{text.setup.title}</h1>
        <p className="setup__subtitle">{text.setup.subtitle}</p>
      </div>
      <ul className="card card--raised setup__tools">
        {tools.map(({ tool, phase, percent }) => (
          <li key={tool} className="setup__tool" data-phase={phase}>
            <div className="setup__tool-header">
              <div className="setting-row__text">
                <div className="setting-row__title">{TOOL_DETAILS[tool].name}</div>
                <div className="setting-row__hint">{text.setup.purposes[tool]}</div>
              </div>
              <div className="setup__phase">
                {text.setup.phases[phase]}
                {phase === "downloading" && percent !== null && ` ${percent}%`}
              </div>
            </div>
            {phase === "downloading" && (
              <ProgressBar label={TOOL_DETAILS[tool].name} percent={percent ?? 0} state="active" />
            )}
          </li>
        ))}
      </ul>
      <div role="alert">
        {failedTool && !isStillWorking && (
          <Alert
            title={
              isConnectionProblem ? text.setup.noConnectionTitle : text.setup.installFailedTitle
            }
            body={isConnectionProblem ? text.setup.noConnectionBody : text.setup.installFailedBody}
          />
        )}
      </div>
      {failedTool && !isStillWorking && (
        <Button variant="primary" className="setup__retry" onClick={onRetry}>
          {text.setup.retry}
        </Button>
      )}
    </div>
  );
}
