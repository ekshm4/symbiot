// View registry and navigation — `01-frontend/01-ui-shell/navigation-and-tabs`,
// behaviours 1, 4 and 6. Keyboard switching (2) is `shortcuts.ts`, history (5)
// is `Navigator.ts`, canvas sub-modes (3) are a later increment.
//
// Nothing here knows which views exist. Each feature section exports its own
// `ViewDef[]` and integration registers them (`app-feature-interface.md` §2),
// so this file must never grow a hardcoded list of ids.

import type { ReactNode } from "react";

export type ViewArea = "main" | "canvas-mode" | "settings" | "side-panel";

export interface ViewDef {
  id: string;
  title: string;
  area: ViewArea;
  /** Tabs are sorted by this (behaviour 1). */
  order: number;
  /**
   * Capabilities the view needs. A view whose requirements are not met is
   * HIDDEN, not disabled — behaviour 1's example is `ai` with no model.
   */
  requires?: string[];
  /**
   * The group this view appears under in the JUMP TO SECTION menu, e.g.
   * "Network". Optional: a view with no section is listed on its own.
   */
  section?: string;
  render: () => ReactNode;
}

/**
 * A place inside a view that the JUMP TO menu and the command palette can both
 * reach (behaviour 4: "all views and palette-searchable sections"). A section
 * is not a view — it is a destination within one, so it carries the params
 * `Navigator.go` needs.
 */
export interface SectionDef {
  id: string;
  title: string;
  /** The view that renders it. Must be a registered view id. */
  viewId: string;
  params?: Record<string, string>;
  /** Extra words the palette should match on. */
  keywords?: string[];
}

export interface ViewRegistry {
  register(def: ViewDef): void;
  /**
   * Register a whole section's view list in one call. Feature sections export
   * their own `ViewDef[]`; integration passes each list here, so adding a
   * section never means editing this file.
   */
  registerAll(defs: readonly ViewDef[]): void;
  /** Views in `area`, sorted by order, with unmet requirements removed. */
  visible(area: ViewArea, capabilities: ReadonlySet<string>): ViewDef[];
  /**
   * Every area's views with unmet requirements removed, for the JUMP TO menu.
   * Requirements still hide a view here: behaviour 1's hiding is about the
   * view, not about the tab strip, and offering a route to a view that cannot
   * render is worse than not listing it.
   */
  available(capabilities: ReadonlySet<string>): ViewDef[];
  registerSection(def: SectionDef): void;
  /** Sections whose owning view is registered and whose requirements are met. */
  sections(capabilities: ReadonlySet<string>): SectionDef[];
  get(id: string): ViewDef | undefined;
  all(): ViewDef[];
}

export function createViewRegistry(): ViewRegistry {
  const views = new Map<string, ViewDef>();
  const sections = new Map<string, SectionDef>();

  const met = (v: ViewDef, capabilities: ReadonlySet<string>) =>
    (v.requires ?? []).every((r) => capabilities.has(r));
  const byOrder = (a: ViewDef, b: ViewDef) =>
    a.order - b.order || a.id.localeCompare(b.id);

  const registry: ViewRegistry = {
    register(def) {
      if (views.has(def.id)) {
        throw new Error(`view "${def.id}" is already registered`);
      }
      views.set(def.id, def);
    },

    registerAll(defs) {
      for (const def of defs) registry.register(def);
    },

    visible(area, capabilities) {
      return [...views.values()]
        .filter((v) => v.area === area)
        .filter((v) => met(v, capabilities))
        .sort(byOrder);
    },

    available(capabilities) {
      return [...views.values()]
        .filter((v) => met(v, capabilities))
        .sort((a, b) => a.area.localeCompare(b.area) || byOrder(a, b));
    },

    registerSection(def) {
      if (sections.has(def.id)) {
        throw new Error(`section "${def.id}" is already registered`);
      }
      sections.set(def.id, def);
    },

    sections(capabilities) {
      // A section whose view was never registered, or whose view is gated off,
      // is dropped rather than listed as a dead end.
      return [...sections.values()].filter((s) => {
        const view = views.get(s.viewId);
        return view !== undefined && met(view, capabilities);
      });
    },

    get: (id) => views.get(id),
    all: () => [...views.values()],
  };

  return registry;
}
