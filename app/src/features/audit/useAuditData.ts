// The audit log, read from the Agent.
//
// `audit.query` returns the records AND the chain status together, which is
// why this reads them in one call rather than two: a page that showed records
// from one moment and a verdict from another could show a tick over a log
// that had changed since it was checked.

import { useCallback, useEffect, useState } from "react";
import type { ActionsAgent, AuditRecord, ChainStatus } from "../actions/types";

/** Ten seconds. The audit log is a record, not a live feed. */
export const AUDIT_POLL_MS = 10_000;

export interface AuditData {
  records: readonly AuditRecord[];
  chain: ChainStatus | null;
  error: string | null;
}

export function useAuditData(agent: ActionsAgent | null): AuditData {
  const [data, setData] = useState<AuditData>({
    records: [],
    chain: null,
    error: null,
  });

  const read = useCallback(async () => {
    if (!agent) {
      setData({
        records: [],
        chain: null,
        // Not an empty log: "no entries" and "nothing to ask" are different
        // sentences, and showing the first for the second would say this
        // machine had done nothing worth recording.
        error: "No Agent is connected, so there is no audit log to read.",
      });
      return;
    }
    try {
      const [page, chain] = await Promise.all([
        agent.auditQuery({ limit: 200 }),
        agent.auditVerify(),
      ]);
      setData({ records: page.items, chain, error: null });
    } catch (e) {
      setData((prev) => ({
        ...prev,
        // The last records stay on screen. Blanking them on a dropped
        // connection would look like the log had been emptied, which for an
        // audit log is the most alarming thing it could do.
        error: `The audit log could not be read: ${
          e && typeof e === "object" && "message" in e ? String(e.message) : "unknown error"
        }`,
      }));
    }
  }, [agent]);

  useEffect(() => {
    let live = true;
    const tick = () => {
      if (live) void read();
    };
    tick();
    const t = setInterval(tick, AUDIT_POLL_MS);
    return () => {
      live = false;
      clearInterval(t);
    };
  }, [read]);

  return data;
}
