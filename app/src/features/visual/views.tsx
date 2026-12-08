// The view list for `01-frontend/09-visual-views`.
//
// This section does NOT register itself in `app/src/shell/views.ts`: two other
// sections are editing that file, and a registry that three branches all append
// to is a guaranteed merge conflict. The parent session calls
// `registry.register` for each entry here at merge time, which is also where
// the live Agent channels get wired in.
//
// It is a `.tsx` file although it contains no JSX: `tsconfig.json`
// type-checks `src/**\/*.ts` with no `jsx` option, so a `.ts` file that
// imports a React component (`.tsx`) fails `tsc --noEmit` with TS6142. The
// shell's own `App.tsx` sits outside that graph for the same reason.
//
// `createVisualViews` takes its data, so the merge can pass the real
// `destinations.list` / `geo.status` / `system_map.get_process_tree` results
// straight through. `visualViews` is the same list with nothing connected yet:
// it renders the honest "no GeoIP database" and "waiting for the first
// connection" states rather than fixture data, because a view that shows
// invented traffic in the shipped shell is indistinguishable from a broken one.

import { createElement } from "react";
import type { ViewDef } from "../../shell/views";
import { GlobeView } from "./globe/GlobeView";
import { ServicesView } from "./services/ServicesView";
import type { ActionUi } from "../../services/actionui";
import type {
  DestinationRecord,
  GeoStatus,
  ProcessNode,
  ProcessRollup,
} from "./types";

export interface VisualViewData {
  destinations: readonly DestinationRecord[];
  geo: GeoStatus;
  rollups: readonly ProcessRollup[];
  tree: readonly ProcessNode[];
  selectedId?: string | null;
  programFilter?: string | null;
  onSelectDestination?: (id: string) => void;
  onSelectProgram?: (program: string | null) => void;
  /**
   * Where "Block it" and "Not a problem" go.
   *
   * Omitted, the two buttons do not render at all — `GlobePanels` checks for
   * the port before drawing them, so a shell with no confirm flow shows no
   * dead controls rather than buttons that swallow a click.
   */
  actionUi?: ActionUi;
}

/** Nothing connected: every view shows its own empty state. */
export const EMPTY_VISUAL_DATA: VisualViewData = {
  destinations: [],
  geo: { databasePresent: false, home: null },
  rollups: [],
  tree: [],
};

export function createVisualViews(data: VisualViewData): ViewDef[] {
  return [
    {
      id: "globe",
      // Sentence case, and under SEE: the redesign's sidebar groups by what
      // the user is doing, and SHOUTING one item in a list of ten is noise.
      title: "Globe",
      icon: "Globe",
      section: "See",
      area: "main",
      // The design's own position in its NAV group.
      order: 1,
      // The design's two-pane Globe: the endpoint list beside the map, with
      // the Map / 3D toggle. `GlobePanels` is folded into the left pane.
      render: () =>
        createElement(GlobeView, {
          destinations: data.destinations,
          rollups: data.rollups,
          geo: data.geo,
          selectedId: data.selectedId ?? null,
          onSelect: data.onSelectDestination,
        }),
    },
    {
      id: "services",
      title: "Services tree",
      icon: "ListTree",
      section: "See",
      area: "main",
      order: 2,
      render: () => createElement(ServicesView, { tree: data.tree }),
    },
  ];
}

export const visualViews: ViewDef[] = createVisualViews(EMPTY_VISUAL_DATA);
