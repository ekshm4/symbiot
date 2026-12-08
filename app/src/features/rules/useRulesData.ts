// The rules, read from the Agent.
//
// `rules.list` is a plain read tool, so this goes through `AgentClient.call`
// rather than the raw RPC the actions use. Once, on mount: a rule file is
// re-read on SIGHUP and not on a timer, so polling it every few seconds would
// ask a question whose answer changes when someone edits a file.

import { useEffect, useState } from "react";
import type { AgentClient } from "../../contracts/types";
import type { RuleRow } from "./RulesView";

export interface RulesData {
  rules: readonly RuleRow[];
  error: string | null;
}

export function useRulesData(agent: AgentClient | null): RulesData {
  const [data, setData] = useState<RulesData>({ rules: [], error: null });

  useEffect(() => {
    if (!agent) {
      setData({
        rules: [],
        // Not an empty list: "no rules" would say this Agent is watching for
        // nothing, which is a different and much worse claim than "there is
        // no Agent to ask".
        error: "No Agent is connected, so there are no rules to show.",
      });
      return;
    }
    let live = true;
    void (async () => {
      try {
        const r = await agent.call<{ items?: RuleRow[] }>("rules.list", {});
        if (!live) return;
        if (!r.ok) {
          setData({
            rules: [],
            error: `This Agent does not serve rules.list (${r.error.code}).`,
          });
          return;
        }
        setData({ rules: r.output?.items ?? [], error: null });
      } catch {
        if (live) setData({ rules: [], error: "The rules could not be read." });
      }
    })();
    return () => {
      live = false;
    };
  }, [agent]);

  return data;
}
