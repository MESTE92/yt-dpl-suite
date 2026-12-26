import { screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { toolStatus } from "../support/demoData";
import { openPage, receive, renderApp } from "./renderApp";

/** Gespeicherte Einstellungen aus dem letzten Aufruf. */
function lastSaved(calls: string[]) {
  const call = calls.filter((entry) => entry.startsWith("saveSettings")).at(-1);
  return call ? JSON.parse(call.slice("saveSettings ".length)) : null;
}

describe("Einstellungen", () => {
  it("wirken sofort, werden aber erst per Knopf gespeichert", async () => {
    const { user, backend } = await renderApp();
    await openPage(user, /^Settings/);
    const root = document.documentElement;
    await user.click(screen.getByRole("button", { name: "Sky blue" }));
    await user.click(screen.getByRole("button", { name: "Large" }));
    await user.click(screen.getByRole("switch", { name: "High contrast" }));
    await user.click(screen.getByRole("switch", { name: "Reduce motion" }));
    expect(root.dataset).toMatchObject({
      accent: "sky",
      textSize: "large",
      contrast: "high",
      motion: "reduced",
    });
    expect(screen.getByText("Unsaved changes")).toBeVisible();
    expect(lastSaved(backend.calls)).toBeNull();

    await user.click(screen.getByRole("button", { name: "Save settings" }));
    expect(await screen.findByText("All settings saved")).toBeVisible();
    expect(lastSaved(backend.calls)).toMatchObject({
      accentColor: "sky",
      textSize: "large",
      highContrast: true,
      reducedMotion: true,
    });
  });

  it("speichern sich beim Verlassen der Seite", async () => {
    const { user, backend } = await renderApp();
    await openPage(user, /^Settings/);
    await user.click(screen.getByRole("button", { name: "Lavender" }));
    await openPage(user, /^Download$/);
    await waitFor(() => expect(lastSaved(backend.calls).accentColor).toBe("lavender"));
    expect(screen.getByRole("status")).toHaveTextContent("Settings saved");
  });

  it("speichern ohne Änderung nichts", async () => {
    const { user, backend } = await renderApp();
    await openPage(user, /^Settings/);
    await user.click(screen.getByRole("button", { name: "Save settings" }));
    await openPage(user, /^Download$/);
    expect(backend.calls).toEqual([]);
  });

  it("melden einen Fehler beim Speichern und bleiben als ungespeichert markiert", async () => {
    const { user, backend } = await renderApp();
    vi.spyOn(backend, "saveSettings").mockRejectedValue("storage");
    await openPage(user, /^Settings/);
    await user.click(screen.getByRole("button", { name: "Soft green" }));
    await user.click(screen.getByRole("button", { name: "Save settings" }));
    expect(await screen.findByText(/Saving failed/)).toBeVisible();
    expect(screen.getByText("Unsaved changes")).toBeVisible();
  });

  it("wechseln die Sprache überall und merken sie sich", async () => {
    const { user, backend } = await renderApp();
    await user.click(screen.getByRole("button", { name: "DE – Deutsch" }));
    expect(screen.getByRole("heading", { name: "Neuer Download" })).toBeVisible();
    expect(document.documentElement.lang).toBe("de");
    await waitFor(() => expect(lastSaved(backend.calls).language).toBe("de"));
  });

  it("setzen alles zurück, nur die Sprache bleibt", async () => {
    const { user, backend } = await renderApp({
      settings: { language: "de", accentColor: "pink", highContrast: true, textSize: "small" },
    });
    await openPage(user, /^Einstellungen/);
    await user.click(screen.getByRole("button", { name: "Zurücksetzen" }));
    await waitFor(() =>
      expect(lastSaved(backend.calls)).toMatchObject({
        language: "de",
        accentColor: "coral",
        highContrast: false,
        textSize: "medium",
      }),
    );
  });

  it("merken sich das Standard-Preset je Modus", async () => {
    const { user } = await renderApp();
    await openPage(user, /^Settings/);
    await user.click(screen.getByRole("button", { name: "720p" }));
    await user.click(screen.getByRole("button", { name: "Audio only" }));
    await user.click(screen.getByRole("button", { name: "M4A" }));
    await user.click(screen.getByRole("button", { name: "Video" }));
    expect(screen.getByRole("button", { name: "720p" })).toHaveAttribute("aria-pressed", "true");
  });

  it("übernehmen einen neuen Ordner, aber keinen abgebrochenen Dialog", async () => {
    const { user, backend } = await renderApp();
    await user.click(screen.getByRole("button", { name: "Change" }));
    expect(await screen.findByText("~/Movies")).toBeVisible();
    vi.spyOn(backend, "chooseDownloadFolder").mockResolvedValue(null);
    await user.click(screen.getByRole("button", { name: "Change" }));
    expect(screen.getByText("~/Movies")).toBeVisible();
  });
});

describe("Hilfsprogramme", () => {
  it("zeigen Version, Stand und Herkunft und suchen nach Updates", async () => {
    const { user, backend } = await renderApp({
      tools: [toolStatus("ytDlp"), toolStatus("ffmpeg", { origin: "system" }), toolStatus("deno")],
    });
    await openPage(user, /^Settings/);
    const section = screen.getByRole("region", { name: "Tools" });
    expect(within(section).getByText(/on your system/)).toBeVisible();
    await user.click(within(section).getByRole("button", { name: "Check for updates" }));
    expect(backend.calls).toEqual(["checkForUpdates"]);
  });

  it("öffnen nur die Webseite des gewählten Programms", async () => {
    const { user, backend } = await renderApp();
    await openPage(user, /^Settings/);
    await user.click(screen.getByRole("button", { name: "Website: Deno" }));
    expect(backend.calls).toEqual(["openToolWebsite deno"]);
  });
});

describe("Einrichtung", () => {
  it("ersetzt die Seiten, zeigt den Fortschritt und endet von selbst", async () => {
    const { backend } = await renderApp({
      tools: [
        toolStatus("ytDlp"),
        toolStatus("ffmpeg", { phase: "downloading", percent: 40 }),
        toolStatus("deno", { phase: "checking" }),
      ],
    });
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Setting up");
    expect(screen.queryByRole("navigation")).not.toBeInTheDocument();
    expect(screen.getByRole("progressbar", { name: "ffmpeg" })).toHaveAttribute(
      "aria-valuenow",
      "40",
    );
    await receive(() =>
      backend.showTools([toolStatus("ytDlp"), toolStatus("ffmpeg"), toolStatus("deno")]),
    );
    expect(screen.getByRole("heading", { name: "New download" })).toBeVisible();
  });

  it.each([
    ["noConnection", "No connection"],
    ["installFailed", "Setup failed"],
  ] as const)("erklärt den Fehler %s und versucht es erneut", async (failure, title) => {
    const { user, backend } = await renderApp({
      tools: [toolStatus("ytDlp", { phase: "failed", failure }), toolStatus("deno")],
    });
    expect(screen.getByRole("alert")).toHaveTextContent(title);
    await user.click(screen.getByRole("button", { name: "Try again" }));
    expect(backend.calls).toContain("checkForUpdates");
    expect(await screen.findByRole("heading", { name: "New download" })).toBeVisible();
  });
});

describe("Titelleiste", () => {
  it("bedient das Fenster", async () => {
    const { user, backend } = await renderApp();
    for (const name of ["Minimize", "Maximize", "Close"]) {
      await user.click(screen.getByRole("button", { name }));
    }
    expect(backend.calls).toEqual(["minimizeWindow", "toggleMaximizeWindow", "closeWindow"]);
  });
});
