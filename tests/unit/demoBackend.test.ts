import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { DemoBackend } from "../../src/backend/demoBackend";
import { queueEntry } from "../support/demoData";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

/** Leere Reaktionen, von denen Tests einzelne prüfen. */
function createHandlers() {
  return {
    onLibraryChanged: vi.fn(),
    onDownloadProgressed: vi.fn(),
    onDownloadFinished: vi.fn(),
    onToolsChanged: vi.fn(),
    onToolUpdated: vi.fn(),
  };
}

it("eine späte Abmeldung trennt nicht die neuere Anmeldung", async () => {
  const backend = new DemoBackend({ library: { queue: [queueEntry()], completed: [] } });
  const [older, newer] = [createHandlers(), createHandlers()];
  const stopOlder = await backend.subscribe(older);
  const stopNewer = await backend.subscribe(newer);
  stopOlder();
  vi.advanceTimersByTime(500);
  expect(older.onDownloadProgressed).not.toHaveBeenCalled();
  expect(newer.onDownloadProgressed).toHaveBeenCalledOnce();
  stopNewer();
  vi.advanceTimersByTime(5000);
  expect(newer.onDownloadProgressed).toHaveBeenCalledOnce();
});
