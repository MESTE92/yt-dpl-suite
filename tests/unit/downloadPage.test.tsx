import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { act, renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useVideoPreview } from "../../src/app/useVideoPreview";
import { BackendContext } from "../../src/backend/BackendContext";
import { DemoBackend } from "../../src/backend/demoBackend";
import { queueEntry } from "../support/demoData";
import { openPage, renderApp } from "./renderApp";

const LINK = "https://example.com/watch";

/** Gibt einen Link ein und lädt die Vorschau. */
async function loadPreview(user: Awaited<ReturnType<typeof renderApp>>["user"], link = LINK) {
  await user.type(screen.getByLabelText("Video URL"), `${link}{Enter}`);
}

describe("Download-Seite", () => {
  it("zeigt nach der Eingabe eine Vorschau mit Titel, Kanal und Dauer", async () => {
    const { user } = await renderApp();
    await loadPreview(user);
    const preview = await screen.findByRole("region", { name: "Preview" });
    expect(within(preview).getByText(/Lofi Coding Session/)).toBeVisible();
    expect(within(preview).getByText("Quiet Hours · 2:04:17")).toBeVisible();
    expect(screen.getByLabelText("Save as")).toHaveValue("Lofi Coding Session — Two Hours of Calm");
  });

  it("startet den Download mit geändertem Namen und gewähltem Preset", async () => {
    const { user, backend } = await renderApp();
    await loadPreview(user);
    const fileName = await screen.findByLabelText("Save as");
    await user.clear(fileName);
    await user.type(fileName, "Mein Video");
    await user.click(screen.getByRole("button", { name: /720p/ }));
    const enqueue = vi.spyOn(backend, "enqueueDownload");
    await user.click(
      within(screen.getByRole("region", { name: "Preview" })).getByRole("button", {
        name: "Download",
      }),
    );

    expect(enqueue).toHaveBeenCalledExactlyOnceWith({
      link: LINK,
      fileName: "Mein Video",
      format: { mode: "video", preset: "720p" },
    });
    expect(await screen.findByRole("heading", { name: "Queue" })).toBeVisible();
    expect(screen.getByRole("status")).toHaveTextContent("Mein Video");
  });

  it("startet bei einem Doppelklick nur einen Download", async () => {
    const { user, backend } = await renderApp();
    await loadPreview(user);
    const preview = await screen.findByRole("region", { name: "Preview" });
    const enqueue = vi
      .spyOn(backend, "enqueueDownload")
      .mockImplementation(() => new Promise(() => {}));
    await user.dblClick(within(preview).getByRole("button", { name: "Download" }));
    expect(enqueue).toHaveBeenCalledOnce();
  });

  it("wechselt mit dem Modus Endung und Presets", async () => {
    const { user } = await renderApp();
    await loadPreview(user);
    await screen.findByRole("region", { name: "Preview" });
    expect(screen.getByText(".mp4")).toBeVisible();
    await user.click(screen.getByRole("button", { name: "Audio only" }));
    expect(screen.getByText(".mp3")).toBeVisible();
    await user.click(screen.getByRole("button", { name: /Opus/ }));
    expect(screen.getByText(".opus")).toBeVisible();
    expect(screen.queryByRole("button", { name: /1080p/ })).not.toBeInTheDocument();
  });

  it.each([
    ["kein-link", "That does not look like a link"],
    ["https://example.com/unavailable", "Video unavailable"],
    ["https://example.com/offline", "No connection"],
  ])("erklärt den Fehler zu %s", async (link, title) => {
    const { user } = await renderApp();
    await loadPreview(user, link);
    expect(await screen.findByRole("alert")).toHaveTextContent(title);
    expect(screen.getByLabelText("Video URL")).toBeInvalid();
    // Beim Weitertippen verschwindet der Fehler wieder.
    await user.type(screen.getByLabelText("Video URL"), "x");
    expect(screen.getByRole("alert")).toBeEmptyDOMElement();
  });

  it("stellt während des Ladens keine zweite Anfrage", async () => {
    const { user, backend } = await renderApp();
    let answer: (info: never) => void = () => {};
    vi.spyOn(backend, "fetchVideoInfo").mockImplementation(
      () => new Promise((resolve) => (answer = resolve as never)),
    );
    await loadPreview(user);
    expect(screen.getByRole("button", { name: "Fetching…" })).toHaveAttribute(
      "aria-disabled",
      "true",
    );
    await user.keyboard("{Enter}");
    expect(backend.fetchVideoInfo).toHaveBeenCalledOnce();
    answer({ link: LINK, title: "Spät", thumbnailUrl: null, durationSeconds: null } as never);
    expect(await screen.findByText("Spät")).toBeVisible();
  });

  it("verwirft Vorschau und Link gemeinsam", async () => {
    const { user } = await renderApp();
    await loadPreview(user);
    await user.click(await screen.findByRole("button", { name: "Discard" }));
    expect(screen.getByLabelText("Video URL")).toHaveValue("");
    expect(screen.queryByRole("region", { name: "Preview" })).not.toBeInTheDocument();
  });

  it("behält die Vorschau beim Wechsel der Seite", async () => {
    const { user } = await renderApp();
    await loadPreview(user);
    await screen.findByRole("region", { name: "Preview" });
    await openPage(user, /^Queue/);
    await openPage(user, /^Download$/);
    expect(screen.getByRole("region", { name: "Preview" })).toBeVisible();
  });

  it("zeigt das Vorschaubild ohne Herkunftsangabe und ersetzt defekte Bilder", async () => {
    const { user, backend, container } = await renderApp();
    vi.spyOn(backend, "fetchVideoInfo").mockResolvedValue({
      link: LINK,
      title: "Mit Bild",
      channel: null,
      durationSeconds: null,
      thumbnailUrl: "https://example.com/bild.jpg",
      suggestedFileName: "Mit Bild",
    });
    await loadPreview(user);
    await screen.findByText("Mit Bild");
    const image = container.querySelector("img");
    expect(image).toHaveAttribute("referrerpolicy", "no-referrer");
    fireEvent.error(image as Element);
    await waitFor(() => expect(container.querySelector("img")).toBeNull());
  });

  it("dreht das 3D-Objekt nur während eines Downloads schneller", async () => {
    const updatePlaybackRate = vi.fn();
    Element.prototype.getAnimations = () => [{ updatePlaybackRate }] as never;
    await renderApp({ library: { queue: [queueEntry()], completed: [] } });
    expect(updatePlaybackRate).toHaveBeenLastCalledWith(1.5);
    document.body.innerHTML = "";
    await renderApp();
    expect(updatePlaybackRate).toHaveBeenLastCalledWith(1);
    delete (Element.prototype as Partial<Element>).getAnimations;
  });
});

describe("useVideoPreview", () => {
  it("ignoriert eine Antwort, die erst nach dem Verwerfen kommt", async () => {
    const backend = new DemoBackend();
    let answer: (info: never) => void = () => {};
    vi.spyOn(backend, "fetchVideoInfo").mockImplementation(
      () => new Promise((resolve) => (answer = resolve as never)),
    );
    const { result } = renderHook(() => useVideoPreview(), {
      wrapper: ({ children }) => <BackendContext value={backend}>{children}</BackendContext>,
    });
    act(() => void result.current.loadPreview());
    act(() => result.current.discardPreview());
    await act(async () => answer({ suggestedFileName: "Spät" } as never));
    expect(result.current.preview.step).toBe("empty");
    expect(result.current.fileName).toBe("");
  });
});
