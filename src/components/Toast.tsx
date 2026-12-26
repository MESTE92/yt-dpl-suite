import type { ToastMessage } from "../app/useToast";

/** Kurzer Hinweis unten rechts. Erfolge bekommen ein animiertes Häkchen. */
export function Toast({ toast }: { toast: ToastMessage | null }) {
  return (
    <div role="status" aria-live="polite" className="toast-area">
      {toast && (
        <div key={toast.id} className={`toast toast--${toast.kind}`}>
          {toast.kind === "success" && (
            <svg className="toast__check" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="11" />
              <path d="M7 12.5l3.5 3.5L17 9" />
            </svg>
          )}
          <span>{toast.text}</span>
        </div>
      )}
    </div>
  );
}
