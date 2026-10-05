// View registry and navigation — `01-frontend/01-ui-shell/navigation-and-tabs`,
// behaviours 1 and 6 (the increment 0 subset; 2-5 are keyboard, canvas modes,
// the JUMP TO menu and history).

import type { ReactNode } from "react";

export type ViewArea = "main" | "canvas-mode" | "settings";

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
  render: () => ReactNode;
}

export interface ViewRegistry {
  register(def: ViewDef): void;
  /** Views in `area`, sorted by order, with unmet requirements removed. */
  visible(area: ViewArea, capabilities: ReadonlySet<string>): ViewDef[];
  get(id: string): ViewDef | undefined;
  all(): ViewDef[];
}

export function createViewRegistry(): ViewRegistry {
  const views = new Map<string, ViewDef>();
  return {
    register(def) {
      if (views.has(def.id)) {
        throw new Error(`view "${def.id}" is already registered`);
      }
      views.set(def.id, def);
    },
    visible(area, capabilities) {
      return [...views.values()]
        .filter((v) => v.area === area)
        .filter((v) => (v.requires ?? []).every((r) => capabilities.has(r)))
        .sort((a, b) => a.order - b.order || a.id.localeCompare(b.id));
    },
    get: (id) => views.get(id),
    all: () => [...views.values()],
  };
}
