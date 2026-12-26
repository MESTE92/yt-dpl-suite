import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "../../src/app/App";
import { BackendContext } from "../../src/backend/BackendContext";
import { DemoBackend, type DemoOptions } from "../../src/backend/demoBackend";

/** Startet die ganze Oberfläche mit einem Ersatz für den Rust-Teil. */
export async function renderApp(options: DemoOptions = {}) {
  const backend = new DemoBackend({ responseDelay: 0, progressPerTick: 0, ...options });
  const user = userEvent.setup();
  const view = render(
    <BackendContext value={backend}>
      <App />
    </BackendContext>,
  );
  await screen.findByRole("heading", { level: 1 });
  return { backend, user, ...view };
}

/** Löst eine Nachricht des Rust-Teils aus und wartet auf die Anzeige. */
export async function receive(message: () => void) {
  await act(async () => message());
}

/** Klickt auf einen Eintrag der Seitenleiste. */
export async function openPage(user: ReturnType<typeof userEvent.setup>, name: RegExp) {
  await user.click(screen.getByRole("button", { name }));
}
