import { isTauri } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { BackendContext } from "./backend/BackendContext";
import { tauriBackend } from "./backend/tauriBackend";
import type { Backend } from "./backend/types";
import "./styles/index.css";

/** Im Browser gibt es beim Entwickeln einen Ersatz, im fertigen Programm nie. */
async function selectBackend(): Promise<Backend> {
  if (import.meta.env.DEV && !isTauri()) {
    const { DemoBackend } = await import("./backend/demoBackend");
    const demoOptions = (window as { demoOptions?: object }).demoOptions;
    return new DemoBackend(demoOptions);
  }
  return tauriBackend;
}

const rootElement = document.getElementById("root");
if (!rootElement) throw new Error("Wurzelelement fehlt");
const root = createRoot(rootElement);

void selectBackend().then((backend) => {
  root.render(
    <StrictMode>
      <BackendContext value={backend}>
        <App />
      </BackendContext>
    </StrictMode>,
  );
});
