import { useCallback, useRef, useState } from "react";
import { useBackend } from "../backend/BackendContext";
import { toErrorCode } from "../backend/errors";
import type { ErrorCode, VideoInfo } from "../backend/types";

export type PreviewState =
  | { step: "empty" }
  | { step: "loading" }
  | { step: "ready"; info: VideoInfo }
  | { step: "error"; code: ErrorCode };

/** Lädt die Vorschau zu einem Link und merkt sich Eingaben beim Seitenwechsel. */
export function useVideoPreview() {
  const backend = useBackend();
  const [link, setLink] = useState("");
  const [fileName, setFileName] = useState("");
  const [preview, setPreview] = useState<PreviewState>({ step: "empty" });
  const latestRequest = useRef(0);

  const changeLink = useCallback((newLink: string) => {
    setLink(newLink);
    setPreview((current) => (current.step === "error" ? { step: "empty" } : current));
  }, []);

  const loadPreview = useCallback(async () => {
    const request = ++latestRequest.current;
    // Antworten auf ältere Anfragen werden ignoriert.
    const showIfLatest = (state: PreviewState) => {
      if (request === latestRequest.current) setPreview(state);
    };
    setPreview({ step: "loading" });
    try {
      const info = await backend.fetchVideoInfo(link);
      if (request === latestRequest.current) setFileName(info.suggestedFileName);
      showIfLatest({ step: "ready", info });
    } catch (error) {
      showIfLatest({ step: "error", code: toErrorCode(error) });
    }
  }, [backend, link]);

  const discardPreview = useCallback(() => {
    latestRequest.current += 1;
    setLink("");
    setFileName("");
    setPreview({ step: "empty" });
  }, []);

  return { link, fileName, preview, changeLink, setFileName, loadPreview, discardPreview };
}

export type VideoPreview = ReturnType<typeof useVideoPreview>;
