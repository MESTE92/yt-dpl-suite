import { useEffect, useRef, type KeyboardEvent } from "react";
import { Button } from "./Button";

interface ConfirmDialogProps {
  title: string;
  body: string;
  confirmLabel: string;
  cancelLabel: string;
  onConfirm(): void;
  onCancel(): void;
}

/** Rückfrage vor dem Löschen. Der sichere Knopf hat zuerst den Fokus. */
export function ConfirmDialog(props: ConfirmDialogProps) {
  const cancelButton = useRef<HTMLButtonElement>(null);
  const confirmButton = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const previouslyFocused = document.activeElement;
    cancelButton.current?.focus();
    return () => {
      if (previouslyFocused instanceof HTMLElement) previouslyFocused.focus();
    };
  }, []);

  /** Escape schließt, Tab wechselt nur zwischen den beiden Knöpfen. */
  function handleKeyDown(event: KeyboardEvent) {
    if (event.key === "Escape") props.onCancel();
    if (event.key !== "Tab") return;
    event.preventDefault();
    const isCancelFocused = document.activeElement === cancelButton.current;
    (isCancelFocused ? confirmButton : cancelButton).current?.focus();
  }

  return (
    <div className="overlay">
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="dialog-title"
        aria-describedby="dialog-body"
        className="dialog"
        onKeyDown={handleKeyDown}
      >
        <div id="dialog-title" className="dialog__title">
          {props.title}
        </div>
        <div id="dialog-body" className="dialog__body">
          {props.body}
        </div>
        <div className="dialog__actions">
          <Button ref={cancelButton} onClick={props.onCancel}>
            {props.cancelLabel}
          </Button>
          <Button ref={confirmButton} variant="primary" onClick={props.onConfirm}>
            {props.confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
}
