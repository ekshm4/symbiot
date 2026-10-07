// details-view behaviour 2 — the primary event as a collapsible field tree,
// with redacted fields shown as `RedactedValue`.
//
// P6 is the whole point of this file. The Agent redacts BEFORE writing, so the
// value that reaches the webview is already the mask (`••• redacted •••`) and
// `symbiot.redactions` records which path was masked and why. The App's job is
// to make that visible. The failure mode this guards against is not leaking a
// secret — the secret never arrived — it is HIDING the redaction, so an
// engineer reads a masked field as an empty one and concludes the capture is
// broken, or worse, reads it as the real value.

import { useState } from "react";
import type { Redaction } from "../../../contracts/types";
import { REDACTION_MASK } from "../plain/format";

export interface FieldTreeProps {
  /** The already-redacted event (or any plain object from it). */
  value: unknown;
  /** `symbiot.redactions` — which paths were masked, and why. */
  redactions: readonly Redaction[];
  /** details-view behaviour 6: Pro opens expanded. */
  defaultExpanded?: boolean;
  /** Dotted path of this node; "" at the root. */
  path?: string;
}

function reasonFor(path: string, redactions: readonly Redaction[]): string | null {
  for (const r of redactions) {
    if (r.field === path) return r.reason;
    // The Agent records `process.args[0]` for an element it masked inside an
    // array. Matching the parent too means the array node is marked as well,
    // so a collapsed tree still says a redaction happened in there.
    if (r.field.startsWith(`${path}[`) || r.field.startsWith(`${path}.`)) return r.reason;
  }
  return null;
}

function isBranch(v: unknown): v is Record<string, unknown> | unknown[] {
  return typeof v === "object" && v !== null;
}

/**
 * motion-and-states.md §1's "Redacted" state: `RedactedValue` with
 * "REDACTED BEFORE WRITE". Composed here because `app/src/ui/components.tsx`
 * does not carry it yet and this section may not add to that file.
 */
export function RedactedValue({ reason }: { reason: string }) {
  return (
    <span
      data-testid="redacted-value"
      data-reason={reason}
      className="t-code"
      style={{
        display: "inline-flex", gap: "var(--sp-2)", alignItems: "center",
        color: "var(--warn)", background: "var(--warn-bg)",
        padding: "0 var(--sp-2)", borderRadius: "var(--r-sm)",
      }}
    >
      <span>{REDACTION_MASK}</span>
      <span className="t-label">REDACTED BEFORE WRITE · {reason}</span>
    </span>
  );
}

export function FieldTree({
  value, redactions, defaultExpanded = false, path = "",
}: FieldTreeProps) {
  if (!isBranch(value)) {
    return <Leaf path={path} value={value} redactions={redactions} />;
  }
  const entries = Array.isArray(value)
    ? value.map((v, i) => [`[${i}]`, v, path === "" ? `[${i}]` : `${path}[${i}]`] as const)
    : Object.entries(value).map(
        ([k, v]) => [k, v, path === "" ? k : `${path}.${k}`] as const,
      );

  return (
    <ul
      data-testid="field-tree"
      style={{ listStyle: "none", margin: 0, paddingLeft: path === "" ? 0 : "var(--sp-4)" }}
    >
      {entries.map(([key, child, childPath]) => (
        <li key={childPath}>
          {isBranch(child) ? (
            <Branch
              label={key}
              path={childPath}
              value={child}
              redactions={redactions}
              defaultExpanded={defaultExpanded}
            />
          ) : (
            <Leaf path={childPath} label={key} value={child} redactions={redactions} />
          )}
        </li>
      ))}
    </ul>
  );
}

function Branch({
  label, path, value, redactions, defaultExpanded,
}: {
  label: string;
  path: string;
  value: Record<string, unknown> | unknown[];
  redactions: readonly Redaction[];
  defaultExpanded: boolean;
}) {
  const [open, setOpen] = useState(defaultExpanded);
  const redactedInside = reasonFor(path, redactions);

  return (
    <>
      <button
        type="button"
        data-testid="field-branch"
        data-path={path}
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className="t-code"
        style={{
          display: "inline-flex", gap: "var(--sp-2)", alignItems: "center",
          minHeight: "var(--hit-min)", background: "transparent",
          border: "1px solid transparent", color: "var(--ink)", cursor: "pointer",
        }}
      >
        <span aria-hidden="true">{open ? "▾" : "▸"}</span>
        <span>{label}</span>
        {/* A collapsed branch must still announce that something inside it was
            masked, or collapsing the tree would hide the redaction. */}
        {!open && redactedInside !== null ? (
          <span className="t-label" data-testid="redacted-inside" style={{ color: "var(--warn)" }}>
            CONTAINS REDACTED
          </span>
        ) : null}
      </button>
      {open ? (
        <FieldTree
          value={value}
          redactions={redactions}
          defaultExpanded={defaultExpanded}
          path={path}
        />
      ) : null}
    </>
  );
}

function Leaf({
  path, label, value, redactions,
}: {
  path: string;
  label?: string;
  value: unknown;
  redactions: readonly Redaction[];
}) {
  const reason = reasonFor(path, redactions);
  return (
    <div
      data-testid="field-leaf"
      data-path={path}
      style={{ display: "flex", gap: "var(--sp-2)", padding: "var(--sp-1) 0" }}
    >
      {label !== undefined ? (
        <span className="t-code" style={{ color: "var(--mut)" }}>{label}</span>
      ) : null}
      {reason !== null ? (
        <RedactedValue reason={reason} />
      ) : (
        // P5: the value is a text child. Captured file names, command lines and
        // DNS questions are data; none of it may become markup.
        <span className="t-code" data-testid="field-value" style={{ color: "var(--ink)" }}>
          {value === null ? "null" : String(value)}
        </span>
      )}
    </div>
  );
}
