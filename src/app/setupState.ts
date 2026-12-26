import type { ToolStatus } from "../backend/types";

/**
 * Der Einrichtungs-Screen erscheint, sobald etwas geladen werden muss,
 * und bleibt, bis alles bereit ist.
 */
export function needsSetup(wasVisible: boolean, tools: ToolStatus[]): boolean {
  if (tools.some(({ phase }) => phase === "downloading" || phase === "failed")) return true;
  return wasVisible && tools.some(({ phase }) => phase !== "ready");
}
