import { screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { EXAMPLE_COMPLETED, EXAMPLE_QUEUE, queueEntry } from "../support/demoData";
import { openPage, receive, renderApp } from "./renderApp";

const library = { queue: EXAMPLE_QUEUE, completed: EXAMPLE_COMPLETED };

/** Findet den Listeneintrag zu einem Titel. */
function itemOf(title: string) {
  const item = screen.getAllByRole("listitem").find((entry) => entry.textContent?.includes(title));
  if (!item) throw new Error(`Kein Eintrag für ${title}`);
  return item;
}

describe("Warteschlange", () => {
  it("zeigt Status, Prozent und passende Knöpfe", async () => {
    const { user } = await renderApp({ library });
    await openPage(user, /^Queue/);

    const running = itemOf("Ocean Waves");
    expect(running).toHaveTextContent("Video · 1080p · Downloading");
    expect(within(running).getByRole("progressbar")).toHaveAttribute("aria-valuenow", "63");
    expect(within(running).getByRole("button", { name: /^Pause/ })).toBeVisible();

    const failed = itemOf("City Rain");
    expect(failed).toHaveTextContent("Failed — connection lost");
    expect(within(failed).getByRole("button", { name: /^Retry/ })).toBeVisible();
    expect(itemOf("Mountain Cabin")).toHaveTextContent("Waiting");
  });

  it("pausiert, setzt fort, wiederholt und bricht den richtigen Download ab", async () => {
    const { user, backend } = await renderApp({ library });
    await openPage(user, /^Queue/);
    await user.click(screen.getByRole("button", { name: "Pause: Ocean Waves at Night" }));
    expect(itemOf("Ocean Waves")).toHaveTextContent("Paused");
    // Der frei gewordene Platz geht an den wartenden Download.
    expect(itemOf("Mountain Cabin")).toHaveTextContent("Downloading");
    await user.click(screen.getByRole("button", { name: "Resume: Ocean Waves at Night" }));
    expect(itemOf("Ocean Waves")).toHaveTextContent("Waiting");
    await user.click(screen.getByRole("button", { name: "Retry: City Rain Walk" }));
    expect(itemOf("City Rain")).not.toHaveTextContent("Failed");
    await user.click(screen.getByRole("button", { name: "Cancel: City Rain Walk" }));
    expect(screen.queryByText("City Rain Walk")).not.toBeInTheDocument();
    expect(backend.calls.at(-1)).toBe("cancelDownload d");
  });

  it("pausiert alle und setzt alle fort", async () => {
    const { user } = await renderApp({ library });
    await openPage(user, /^Queue/);
    await user.click(screen.getByRole("button", { name: "Pause all" }));
    expect(screen.queryByText(/Downloading/)).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Resume all" }));
    expect(screen.getAllByText(/Downloading/)).toHaveLength(2);
  });

  it("bietet keinen Sammelknopf an, wenn er nichts bewirken würde", async () => {
    const { user } = await renderApp({
      library: { queue: [queueEntry({ status: "failed" })], completed: [] },
    });
    await openPage(user, /^Queue/);
    expect(screen.queryByRole("button", { name: /all$/ })).not.toBeInTheDocument();
  });

  it("zeigt „fast fertig“ und übernimmt neue Prozentwerte", async () => {
    const { user, backend } = await renderApp({ library, progressPerTick: 35 });
    await openPage(user, /^Queue/);
    await waitFor(() => expect(itemOf("Ocean Waves")).toHaveTextContent("Almost done"), {
      timeout: 2000,
    });
    expect(itemOf("Ocean Waves")).toHaveTextContent("98%");
    expect(backend.calls).toEqual([]);
  });

  it("verschiebt fertige Downloads und meldet sie", async () => {
    const { user } = await renderApp({
      library: { queue: [queueEntry({ percent: 90 })], completed: [] },
      progressPerTick: 50,
    });
    await openPage(user, /^Queue/);
    expect(await screen.findByText("Nothing is downloading right now.")).toBeVisible();
    expect(screen.getByRole("status")).toHaveTextContent("Download finished — Lofi Coding Session");
    await openPage(user, /^Completed/);
    expect(itemOf("Lofi Coding Session")).toBeVisible();
  });
});

describe("Seitenleiste", () => {
  it("zeigt Anzahl und Gesamtfortschritt", async () => {
    await renderApp({ library });
    expect(screen.getByRole("img", { name: "4 in queue, 32% done" })).toBeVisible();
    expect(screen.getByRole("img", { name: "3 completed" })).toBeVisible();
  });
  it("zeigt ohne Einträge weder Ring noch Zähler", async () => {
    await renderApp();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
  });
});

describe("Abgeschlossen", () => {
  it("zeigt Format und Größe und öffnet den richtigen Eintrag", async () => {
    const { user, backend } = await renderApp({ library });
    await openPage(user, /^Completed/);
    expect(itemOf("Forest Morning")).toHaveTextContent("Video · Best · 1.4 GB");
    await user.click(screen.getByRole("button", { name: "Play: Piano Sketches" }));
    await user.click(screen.getByRole("button", { name: "Show in folder: Campfire Stories" }));
    await user.click(screen.getByRole("button", { name: "Remove: Piano Sketches" }));
    expect(backend.calls).toEqual(["playCompleted f", "revealCompleted g", "removeCompleted f"]);
    expect(screen.queryByText("Piano Sketches")).not.toBeInTheDocument();
  });

  it("erklärt, wenn die Datei verschwunden ist", async () => {
    const { user, backend } = await renderApp({ library });
    vi.spyOn(backend, "playCompleted").mockRejectedValue("fileMissing");
    await openPage(user, /^Completed/);
    await user.click(screen.getByRole("button", { name: "Play: Piano Sketches" }));
    expect(await screen.findByText(/The file is no longer there/)).toBeVisible();
  });

  it("leert die Liste erst nach der Rückfrage", async () => {
    const { user, backend } = await renderApp({ library });
    await openPage(user, /^Completed/);
    const clearButton = screen.getByRole("button", { name: "Clear list" });
    await user.click(clearButton);
    expect(screen.getByRole("dialog", { name: "Clear the list?" })).toBeVisible();
    expect(screen.getByRole("button", { name: "Keep list" })).toHaveFocus();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(clearButton).toHaveFocus();
    expect(backend.calls).toEqual([]);

    await user.click(clearButton);
    // Tab bleibt im Fenster und erreicht den Lösch-Knopf.
    await user.tab();
    await user.keyboard("{Enter}");
    expect(await screen.findByText("Finished downloads will appear here.")).toBeVisible();
    expect(backend.calls).toEqual(["clearCompleted"]);
  });
});

describe("Meldungen", () => {
  it("meldet ein aktualisiertes Hilfsprogramm", async () => {
    const { backend } = await renderApp();
    await receive(() => backend.announceToolUpdate("ytDlp"));
    expect(screen.getByRole("status")).toHaveTextContent("yt-dlp");
  });
  it("blendet Hinweise von selbst wieder aus", async () => {
    const { backend } = await renderApp();
    await receive(() => backend.announceToolUpdate("ytDlp"));
    await waitFor(() => expect(screen.getByRole("status")).toBeEmptyDOMElement(), {
      timeout: 4000,
    });
  });
});
