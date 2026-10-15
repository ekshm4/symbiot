// View registry and navigation — `01-frontend/01-ui-shell/navigation-and-tabs`,
// behaviours 1, 4 and 6. Keyboard switching (2) is `shortcuts.ts`, history (5)
// is `Navigator.ts`, canvas sub-modes (3) are a later increment.
//
// Nothing here knows which views exist. Each feature section exports its own
// `ViewDef[]` and integration registers them (`app-feature-interface.md` §2),
// so this file must never grow a hardcoded list of ids.

import type { ReactNode } from "react";
import type { IconName } from "../ui/icons";

export type ViewArea = "main" | "canvas-mode" | "settings" | "side-panel";

export interface ViewDef {
  id: string;
  title: string;
  /**
   * The Lucide icon the sidebar draws, by name.
   *
   * On the view rather than in a lookup the sidebar owns, because the
   * design's own `NAV` carries it per view (`['globe', 'Globe', 'Globe']`) —
   * and a feature that registers a view should not have to edit the shell to
   * be drawn.
   */
  icon?: IconName;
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
  /**
   * Mount one feature section, isolating its failure.
   *
   * `registerAll` throws, which is right for a programming mistake found in
   * a test — but at startup it means one bad section stops every later one
   * from mounting, and the user is left with a window missing views nobody
   * told them about. `mount` catches, records, and carries on
   * (`99-integration/agent-app-wiring` behaviour 6).
   *
   * Returns true when the section mounted.
   */
  mount(featureId: string, register: (r: ViewRegistry) => void): boolean;
  /** Features that failed to mount, with the reason, for the modules view. */
  failures(): ReadonlyArray<{ feature: string; reason: string }>;
  /** Sections whose owning view is registered and whose requirements are met. */
  sections(capabilities: ReadonlySet<string>): SectionDef[];
  get(id: string): ViewDef | undefined;
  all(): ViewDef[];
}

export function createViewRegistry(): ViewRegistry {
  const views = new Map<string, ViewDef>();
  const sections = new Map<string, SectionDef>();
  const failed: { feature: string; reason: string }[] = [];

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

    mount(featureId, register) {
      // What a half-mounted section leaves behind matters: a feature that
      // registered two views and then threw would otherwise leave those two
      // in place, so the shell shows part of a feature that did not start.
      // The ids it added are rolled back.
      const before = new Set(views.keys());
      const beforeSections = new Set(sections.keys());
      try {
        register(registry);
        return true;
      } catch (e) {
        for (const id of [...views.keys()]) {
          if (!before.has(id)) views.delete(id);
        }
        for (const id of [...sections.keys()]) {
          if (!beforeSections.has(id)) sections.delete(id);
        }
        const reason = e instanceof Error ? e.message : String(e);
        failed.push({ feature: featureId, reason });
        // The CI log, as behaviour 6 requires. `console.error` rather than a
        // thrown error, because the point is that startup continues.
        console.error(`[shell] feature "${featureId}" failed to mount: ${reason}`);
        return false;
      }
    },

    failures() {
      return failed;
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
