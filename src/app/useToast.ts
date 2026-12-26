import { useCallback, useEffect, useRef, useState } from "react";

const VISIBLE_MILLISECONDS = 3200;

export type ToastKind = "success" | "info" | "error";

export interface ToastMessage {
  id: number;
  text: string;
  kind: ToastKind;
}

/** Zeigt immer nur den neuesten Hinweis und blendet ihn wieder aus. */
export function useToast() {
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const nextId = useRef(1);

  const showToast = useCallback((text: string, kind: ToastKind = "info") => {
    setToast({ id: nextId.current++, text, kind });
  }, []);

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), VISIBLE_MILLISECONDS);
    return () => clearTimeout(timer);
  }, [toast]);

  return { toast, showToast };
}
