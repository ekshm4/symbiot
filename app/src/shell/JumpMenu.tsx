// JUMP TO SECTION — `01-frontend/01-ui-shell/navigation-and-tabs`, behaviour 4:
// "The JUMP TO SECTION menu lists all views and palette-searchable sections."
//
// The tab strip shows one area. This shows everything a user can reach, which
// is the only way to find a view that is not a top-level tab (a settings panel,
// a canvas sub-mode) without knowing the command palette exists.

import { useEffect, useMemo, useRef, useState } from "react";
import type { SectionDef, ViewDef, ViewRegistry } from "./views";

export interface JumpMenuProps {
  registry: ViewRegistry;
  /** Capabilities currently available, e.g. `new Set(["agent", "ai"])`. */
  capabilities: ReadonlySet<string>;
  /** Called with a view id, and with a section's params when one is chosen. */
  onJump: (viewId: string, params?: Record<string, string>) => void;
  label?: string;
  /**
   * Controlled open state. With it, the menu is opened by whatever owns the
   * state — the top bar's search box — and this component stops owning it.
   * Without it, it keeps its own, so the standalone JUMP TO SECTION button
   * still works on its own.
   */
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  /**
   * Hide this component's own button. Set when something else opens it, and
   * the panel then floats over the window instead of hanging off a trigger
   * that is not there.
   */
  hideTrigger?: boolean;
}

interface Entry {
  key: string;
  title: string;
  group: string;
  viewId: string;
  params?: Record<string, string>;
}

function entriesFor(
  views: readonly ViewDef[], sections: readonly SectionDef[],
): Entry[] {
  const out: Entry[] = views.map((v) => ({
    key: `view:${v.id}`,
    title: v.title,
    group: v.section ?? v.area,
    viewId: v.id,
  }));
  for (const s of sections) {
    out.push({
      key: `section:${s.id}`,
      title: s.title,
      group: views.find((v) => v.id === s.viewId)?.title ?? s.viewId,
      viewId: s.viewId,
      params: s.params,
    });
  }
  return out;
}

export function JumpMenu({
  registry, capabilities, onJump, label = "JUMP TO SECTION",
  open: openProp, onOpenChange, hideTrigger = false,
}: JumpMenuProps) {
  const [ownOpen, setOwnOpen] = useState(false);
  const open = openProp ?? ownOpen;
  const setOpen = (next: boolean) => {
    if (openProp === undefined) setOwnOpen(next);
    onOpenChange?.(next);
  };
  const [query, setQuery] = useState("");
  const buttonRef = useRef<HTMLButtonElement | null>(null);

  // Read the registry on every open, not once. Feature modules can register a
  // view after startup (a module enabled from settings), and a menu built at
  // mount would never show it.
  const entries = useMemo(
    () =>
      open
        ? entriesFor(registry.available(capabilities), registry.sections(capabilities))
        : [],
    [open, registry, capabilities],
  );

  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return entries;
    // Matched on the title AND its group, so "act" finds the Act group's
    // screens and not only a view called Act.
    return entries.filter(
      (e) => e.title.toLowerCase().includes(q) || e.group.toLowerCase().includes(q),
    );
  }, [entries, query]);

  // The query is per OPENING. A palette that reopens still filtered to the
  // last search looks broken, and the user cannot see why half the app is
  // missing.
  useEffect(() => {
    if (!open) setQuery("");
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      setOpen(false);
      // Focus goes back to the control that opened the menu; otherwise a
      // keyboard user is dropped at the top of the document.
      buttonRef.current?.focus();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open]);

  const groups = [...new Set(shown.map((e) => e.group))];

  return (
    <div style={{ position: "relative" }}>
      {hideTrigger ? null : (
      <button
        ref={buttonRef}
        type="button"
        className="t-label"
        aria-expanded={open}
        aria-haspopup="menu"
        onClick={() => setOpen(!open)}
        style={{
          minHeight: "var(--hit-min)", padding: "0 var(--sp-3)",
          borderRadius: "var(--r-md)", border: "1px solid var(--ln)",
          background: "transparent", color: "var(--mut)", cursor: "pointer",
        }}
      >
        {label}
      </button>
      )}

      {open ? (
        <div
          role="menu"
          aria-label={label}
          data-testid="jump-menu"
          className={hideTrigger ? "materialize" : undefined}
          style={
            hideTrigger
              ? {
                  position: "fixed", top: "15vh", left: "50%",
                  transform: "translateX(-50%)", zIndex: 60,
                  width: "min(32rem, 92vw)", maxHeight: "60vh", overflow: "auto",
                  padding: "var(--sp-2)", background: "var(--srf)",
                  border: "1px solid var(--ln)", borderRadius: "var(--r-lg)",
                  boxShadow: "var(--shadow-lg)",
                }
              : {
                  position: "absolute", top: "100%", left: 0, zIndex: 30,
                  minWidth: 220, maxHeight: 360, overflow: "auto",
                  padding: "var(--sp-2)", background: "var(--srf)",
                  border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                  boxShadow: "var(--shadow)",
                }
          }
        >
          <input
            data-testid="jump-filter"
            aria-label="Filter screens"
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Go to…"
            style={{ width: "100%", marginBottom: "var(--sp-2)" }}
          />
          {entries.length === 0 ? (
            <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
              No views are registered yet.
            </p>
          ) : shown.length === 0 ? (
            <p className="t-body" data-testid="jump-none"
               style={{ margin: 0, padding: "var(--sp-2)", color: "var(--mut)" }}>
              Nothing matches “{query}”.
            </p>
          ) : null}
          {groups.map((group) => (
            <div key={group} role="group" aria-label={group}>
              <div className="t-label" style={{ color: "var(--dim)",
                                                padding: "var(--sp-1) var(--sp-2)" }}>
                {group}
              </div>
              {shown.filter((e) => e.group === group).map((e) => (
                <button
                  key={e.key}
                  type="button"
                  role="menuitem"
                  className="t-body"
                  onClick={() => {
                    setOpen(false);
                    onJump(e.viewId, e.params);
                  }}
                  style={{
                    display: "block", width: "100%", textAlign: "left",
                    minHeight: "var(--hit-min)", padding: "0 var(--sp-2)",
                    border: "none", background: "transparent",
                    color: "var(--ink)", cursor: "pointer",
                  }}
                >
                  {e.title}
                </button>
              ))}
            </div>
          ))}
        </div>
      ) : null}
    </div>
  );
}
