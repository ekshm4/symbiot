// This section's views, exported rather than registered.
//
// `shell/views.ts` owns the registry and is owned by 01-ui-shell; a feature
// that registers itself cannot be mounted twice in one process and cannot be
// tested without the shell. So the section exports a list and integration
// (`01-frontend/99`) registers it — which is also what
// `app-feature-interface.md` §2 means by a `FeatureModule`'s `views`.

import type { ReactNode } from "react";
import type { ViewDef } from "../../shell/views";
import type { SliceDef } from "../../state/store";
import { alertsSlice } from "./alerts/slice";

export const USER_LAYER_FEATURE_ID = "user-layer";

/**
 * What the shell needs to render this section's main view. It is passed in
 * rather than imported because the shell owns the services
 * (`AppContext` in app-feature-interface.md §2) and this section must not
 * reach for any of them itself.
 */
export interface UserLayerViewFactory {
  (): ReactNode;
}

/**
 * The section's views. `order: 2` puts ALERTS after the shell's own STREAM tab
 * from increment 0; the shell sorts by this (navigation-and-tabs behaviour 1).
 */
export function userLayerViews(render: UserLayerViewFactory): ViewDef[] {
  return [
    {
      id: "alerts",
      // Sentence case: the redesign labels navigation the way it labels
      // everything else, and SHOUTING one item in a list of ten is noise.
      title: "Alerts",
      icon: "Bell",
      area: "main",
      // ACT is the sidebar's third group — what needs the user, after what
      // the machine is doing.
      section: "Act",
      // After the three the design lists under Act, because this is the one
      // screen it does not name: the design reaches alerts through Home's
      // "Needs you" panel and the bell. A user looking for "my alerts" goes
      // to Act, so it lives there.
      order: 9,
      // `requires: ["agent"]` is deliberately NOT set: the inbox's empty state
      // and the "no Agent" case are different sentences, and hiding the tab
      // when no Agent is connected would tell a worried user nothing at all.
      render,
    },
  ];
}

/** The slices this section contributes (`ui-state-architecture`). */
export const userLayerSlices: SliceDef<unknown>[] = [
  alertsSlice as unknown as SliceDef<unknown>,
];
