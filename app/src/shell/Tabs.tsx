// navigation-and-tabs behaviours 1 and 6.

import { EmptyState } from "../ui/components";
import type { ViewDef, ViewRegistry } from "./views";

export interface TabsProps {
  views: ViewDef[];
  activeId: string;
  onSelect: (id: string) => void;
}

export function Tabs({ views, activeId, onSelect }: TabsProps) {
  return (
    <div role="tablist" aria-label="Main views" style={{ display: "flex", gap: 2 }}>
      {views.map((v) => {
        const active = v.id === activeId;
        return (
          <button
            key={v.id}
            role="tab"
            aria-selected={active}
            onClick={() => onSelect(v.id)}
            className="t-label"
            style={{
              minHeight: "var(--hit-min)",
              padding: "0 var(--sp-3)",
              border: "none",
              borderBottom: `2px solid ${active ? "var(--ok)" : "transparent"}`,
              background: "transparent",
              color: active ? "var(--ink)" : "var(--mut)",
              cursor: "pointer",
            }}
          >
            {v.title}
          </button>
        );
      })}
    </div>
  );
}

export interface ViewHostProps {
  registry: ViewRegistry;
  activeId: string;
  onSelect: (id: string) => void;
  fallbackId?: string;
}

/**
 * Behaviour 6: "An unknown view id shows an empty state with a link back, never
 * a crash." Rendering nothing, or throwing, are both the failure this forbids —
 * so an unknown id is handled here rather than anywhere a view might not exist.
 */
export function ViewHost({ registry, activeId, onSelect, fallbackId }: ViewHostProps) {
  const view = registry.get(activeId);
  if (!view) {
    const back = fallbackId ? registry.get(fallbackId) : registry.all()[0];
    return (
      <EmptyState title={`There is no view called "${activeId}"`}>
        <p className="t-body" style={{ color: "var(--mut)", maxWidth: 420 }}>
          It may have been renamed, or it belongs to a module that is not
          installed. Nothing is broken.
        </p>
        {back ? (
          <button
            type="button"
            className="t-label"
            onClick={() => onSelect(back.id)}
            style={{
              minHeight: "var(--hit-min)", padding: "0 var(--sp-4)",
              borderRadius: "var(--r-md)", border: "1px solid var(--ln)",
              background: "transparent", color: "var(--ok)", cursor: "pointer",
            }}
          >
            Go to {back.title}
          </button>
        ) : null}
      </EmptyState>
    );
  }
  return <>{view.render()}</>;
}
