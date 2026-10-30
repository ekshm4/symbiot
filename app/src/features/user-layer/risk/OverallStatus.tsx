// risk-levels behaviours 2, 3 and 4 — the one line that answers "am I OK?".

import type { AgentClient } from "../../../contracts/types";
import type { Alert, DesktopNotifier } from "../types";
import { useAlertFeed } from "../alerts/feed";
import { selectCountsByRisk } from "../alerts/slice";
import { RiskBadge } from "../../../ui/primitives";
import { RISK_LEVELS, countsByRisk, openAlerts, overallLine, type RiskCounts } from "./risk";

export interface OverallStatusProps {
  counts: RiskCounts;
}

/**
 * Behaviour 2's line and behaviour 3's counts.
 *
 * A level with nothing open is omitted rather than shown as a zero: "FYI 0 ·
 * WATCH 0 · ACT NOW 0" next to "All clear" is three ways of saying the same
 * thing, and it makes the one number that matters harder to find.
 */
export function OverallStatus({ counts }: OverallStatusProps) {
  const present = RISK_LEVELS.filter((level) => counts[level] > 0);

  return (
    <div
      role="status"
      data-testid="overall-status"
      style={{ display: "flex", alignItems: "center", gap: "var(--sp-3)" }}
    >
      <span className="t-h3" data-testid="overall-line" style={{ color: "var(--ink)" }}>
        {overallLine(counts)}
      </span>
      {present.map((level) => (
        <span
          key={level}
          data-testid={`count-${level}`}
          style={{ display: "inline-flex", alignItems: "center", gap: "var(--sp-2)" }}
        >
          <RiskBadge level={level} />
          <span className="t-meta" style={{ color: "var(--mut)" }}>{counts[level]}</span>
        </span>
      ))}
    </div>
  );
}

export interface LiveOverallStatusProps {
  agent: AgentClient | null;
  initial?: readonly Alert[];
  notifier?: DesktopNotifier;
}

/**
 * Behaviour 4: "counts update live". The counts are recomputed from the feed
 * on every batch rather than incremented, so a re-sent alert (a `group.count`
 * bump arrives as the same `alert.id`) cannot be counted twice.
 */
export function LiveOverallStatus({ agent, initial, notifier }: LiveOverallStatusProps) {
  const { state } = useAlertFeed(agent, { initial, notifier });
  return <OverallStatus counts={selectCountsByRisk(state)} />;
}

/** For callers holding a plain list rather than the slice. */
export function countsOf(alerts: readonly Alert[]): RiskCounts {
  return countsByRisk(openAlerts(alerts));
}
