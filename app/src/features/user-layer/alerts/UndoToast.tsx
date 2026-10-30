// alert-cards behaviour 5: "Not a problem" removes the card with an Undo
// toast for 10 s.
//
// The toast is not decoration. Marking an alert a false positive is a
// judgement a user can make by mistake on a card they only half-read, and the
// alert is gone from the inbox the moment they do. Ten seconds to take it back
// is what makes the action safe to offer at all — without it the only recovery
// is finding the alert again in a list it has been removed from.

import { useEffect, useState } from "react";
import { Toast } from "../../../ui/primitives";
import { UNDO_MS } from "../../../services/actionui";

export interface UndoToastProps {
  /** What was marked, for the sentence. */
  label: string;
  onUndo: () => void;
  /** Called when the window closes without an undo, so the caller can commit. */
  onExpire?: () => void;
  /** Injected in tests; real callers leave it alone. */
  nowMs?: () => number;
}

export function UndoToast({ label, onUndo, onExpire }: UndoToastProps) {
  const [gone, setGone] = useState(false);

  useEffect(() => {
    // One timer, cleared on unmount. A toast whose timer outlives it calls
    // `onExpire` for a card the user already undid.
    const t = setTimeout(() => {
      setGone(true);
      onExpire?.();
    }, UNDO_MS);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (gone) return null;
  return (
    // `Toast` takes no test id, so the wrapper carries one.
    <div data-testid="undo-toast">
      <Toast kind="info">
      <span>{label} marked not a problem.</span>
      <button
        type="button"
        className="t-label"
        data-testid="undo"
        onClick={() => {
          setGone(true);
          onUndo();
        }}
        style={{
          minHeight: "var(--hit-min)",
          padding: "0 var(--sp-3)",
          borderRadius: "var(--r-sm)",
          border: "1px solid var(--ln)",
          background: "transparent",
          color: "var(--ok)",
          cursor: "pointer",
        }}
      >
        Undo
      </button>
      </Toast>
    </div>
  );
}
