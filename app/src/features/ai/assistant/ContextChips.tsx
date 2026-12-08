// Context chips — `01-frontend/05-ai-ui/assistant-panel`, behaviour 2: "the
// current screen and the selected item are attached as context chips …; each
// chip can be removed, and '+ Add context' offers @alert, @process,
// @destination and @machine."
//
// Removable is the point. The chips are what the question is about, so a user
// who cannot drop one cannot ask about anything except what the App assumed.

import { useState } from "react";
import { IconButton } from "../../../ui/components";
import { ADDABLE_CONTEXT, type ContextChip, type ContextKind } from "../types";

export interface ContextChipsProps {
  chips: readonly ContextChip[];
  onRemove: (id: string) => void;
  /** Called with the kind the user picked from "+ Add context". */
  onAdd?: (kind: ContextKind) => void;
}

export function ContextChips({ chips, onRemove, onAdd }: ContextChipsProps) {
  const [adding, setAdding] = useState(false);

  return (
    <div data-testid="context-chips"
         style={{ display: "flex", flexWrap: "wrap", gap: "var(--sp-2)",
                  alignItems: "center" }}>
      {chips.length === 0 ? (
        <span className="t-meta" style={{ color: "var(--dim)" }}>
          Nothing attached
        </span>
      ) : null}

      {chips.map((chip) => (
        <span
          key={chip.id}
          data-testid={`chip-${chip.id}`}
          className="t-label"
          style={{ display: "inline-flex", alignItems: "center", gap: "var(--sp-1)",
                   padding: "0 var(--sp-1) 0 var(--sp-2)",
                   borderRadius: "var(--r-pill)", border: "1px solid var(--ln)",
                   background: "var(--neutral-bg)", color: "var(--ink)" }}
        >
          {chip.label}
          {/* The label names the chip, not just "remove": with four chips
              attached, four buttons called "Remove" are indistinguishable to
              anyone not looking at the screen. */}
          <IconButton label={`Remove ${chip.label} from context`} icon="✕"
                      onClick={() => onRemove(chip.id)} />
        </span>
      ))}

      {onAdd ? (
        <>
          <button
            type="button"
            className="t-label"
            aria-expanded={adding}
            onClick={() => setAdding((v) => !v)}
            style={{ minHeight: "var(--hit-min)", padding: "0 var(--sp-2)",
                     borderRadius: "var(--r-pill)",
                     border: "1px dashed var(--ln)", background: "transparent",
                     color: "var(--mut)", cursor: "pointer" }}
          >
            + Add context
          </button>
          {adding ? (
            <span role="group" aria-label="Add context"
                  style={{ display: "flex", gap: "var(--sp-1)" }}>
              {ADDABLE_CONTEXT.map((kind) => (
                <button
                  key={kind}
                  type="button"
                  className="t-label"
                  onClick={() => {
                    setAdding(false);
                    onAdd(kind);
                  }}
                  style={{ minHeight: "var(--hit-min)", padding: "0 var(--sp-2)",
                           borderRadius: "var(--r-sm)",
                           border: "1px solid var(--ln)", background: "transparent",
                           color: "var(--info)", cursor: "pointer" }}
                >
                  @{kind}
                </button>
              ))}
            </span>
          ) : null}
        </>
      ) : null}
    </div>
  );
}
