// The plans the Agent is holding.
//
// Polled rather than pushed: there is no `actions.subscribe`, and a plan
// changes when a human acts on it — which this screen already knows about,
// because it is the screen they acted on. The poll is what catches a plan
// created somewhere else (the CLI, another window).

import { useCallback, useEffect, useState } from "react";
import type { ActionsAgent, Plan } from "../actions/types";

export const PLANS_POLL_MS = 5_000;

export interface PlansData {
  plans: readonly Plan[];
  error: string | null;
  /** Re-read now — after a confirm or a cancel, so the screen does not lag. */
  refresh: () => void;
}

export function usePlansData(agent: ActionsAgent | null): PlansData {
  const [plans, setPlans] = useState<readonly Plan[]>([]);
  const [error, setError] = useState<string | null>(null);

  const read = useCallback(async () => {
    if (!agent) {
      setPlans([]);
      // Not "no plans": that would say nothing is outstanding on a machine
      // nobody is connected to, which is a claim rather than an absence.
      setError("No Agent is connected, so there are no plans to show.");
      return;
    }
    try {
      setPlans(await agent.list());
      setError(null);
    } catch (e) {
      setError(
        `The plans could not be read: ${
          e && typeof e === "object" && "message" in e ? String(e.message) : "unknown error"
        }`,
      );
    }
  }, [agent]);

  useEffect(() => {
    let live = true;
    const tick = () => { if (live) void read(); };
    tick();
    const t = setInterval(tick, PLANS_POLL_MS);
    return () => { live = false; clearInterval(t); };
  }, [read]);

  return { plans, error, refresh: () => void read() };
}
