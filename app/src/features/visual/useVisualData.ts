/**
 * Poll the Agent for the visual views' data.
 *
 * A poll rather than a subscription because the two tools are reads and the
 * Agent throttles rollup pushes to once a second anyway — there is nothing to
 * gain from a channel here, and a poll has no reconnect logic to get wrong.
 *
 * The interval is deliberately slow. The Globe is a situational view someone
 * leaves open; re-rendering it four times a second would spend battery to
 * show the same picture, and `services-tree` behaviour 2 asks for a bounded
 * refresh rate for exactly that reason.
 */
import { useEffect, useRef, useState } from "react";
import type { AgentClient } from "../../contracts/types";
import { loadVisualData } from "./live";
import { EMPTY_VISUAL_DATA, type VisualViewData } from "./views";

export const VISUAL_POLL_MS = 2000;

export interface VisualState {
  data: VisualViewData;
  /** True until the first result arrives, so the view can say "looking" */
  /** rather than "nothing here" — they are different facts. */
  loading: boolean;
}

export function useVisualData(
  agent: AgentClient | null,
  intervalMs = VISUAL_POLL_MS,
): VisualState {
  const [state, setState] = useState<VisualState>({
    data: EMPTY_VISUAL_DATA,
    loading: !!agent,
  });
  // The latest result wins. Without this a slow poll that started first can
  // land after a fast one that started later and show older data.
  const seq = useRef(0);

  useEffect(() => {
    if (!agent) {
      setState({ data: EMPTY_VISUAL_DATA, loading: false });
      return;
    }
    let stopped = false;
    const tick = async () => {
      const mine = ++seq.current;
      const data = await loadVisualData(agent, Date.now());
      if (stopped || mine !== seq.current) return;
      setState({ data, loading: false });
    };
    void tick();
    const t = setInterval(() => void tick(), intervalMs);
    return () => {
      stopped = true;
      clearInterval(t);
    };
  }, [agent, intervalMs]);

  return state;
}
