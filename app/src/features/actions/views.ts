// This section's views and slices, exported rather than registered.
//
// `shell/views.ts` owns the registry and is owned by 01-ui-shell; a feature
// that registers itself cannot be mounted twice in one process and cannot be
// tested without the shell. So the section exports a list and integration
// (`01-frontend/99`) registers it — which is also what
// `app-feature-interface.md` §2 means by a `FeatureModule`'s `views`, and the
// arrangement `features/user-layer/views.ts` already uses.

import type { ReactNode } from "react";
import type { ViewDef } from "../../shell/views";
import type { SliceDef } from "../../state/store";
import { ACTIONS_FEATURE_ID, plansSlice } from "./slice";

export { ACTIONS_FEATURE_ID };

/**
 * What the shell needs to render one of this section's views. Passed in rather
 * than imported because the shell owns the services (`AppContext` in
 * app-feature-interface.md §2) and this section must not reach for any of them
 * itself — least of all the Agent, which is the one object that can change the
 * machine.
 */
export interface ActionsViewFactory {
  (): ReactNode;
}

export interface ActionsViewFactories {
  /** The AGENT panel (`PlanView`). */
  plan: ActionsViewFactory;
  /** The read-only audit timeline (`AuditView`). */
  audit: ActionsViewFactory;
}

/**
 * The section's views.
 *
 * `order: 3` and `4` put AGENT and AUDIT after the shell's STREAM tab
 * (order 1) and the user layer's ALERTS tab (order 2); the shell sorts by this
 * (navigation-and-tabs behaviour 1).
 *
 * Neither sets `requires: ["agent"]`. "No Agent is connected" and "nothing has
 * happened yet" are different sentences, and hiding the AUDIT tab when the
 * Agent is offline would tell a worried person nothing at all — the audit log
 * is exactly what they came to read.
 */
export function actionsViews(render: ActionsViewFactories): ViewDef[] {
  return [
    { id: "plan", title: "AGENT", area: "main", order: 3, render: render.plan },
    { id: "audit", title: "AUDIT", area: "main", order: 4, render: render.audit },
  ];
}

/** The slices this section contributes (`ui-state-architecture`). */
export const actionsSlices: SliceDef<unknown>[] = [
  plansSlice as unknown as SliceDef<unknown>,
];
