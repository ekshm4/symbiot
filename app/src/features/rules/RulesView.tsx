// Rules — what decides that something becomes an alert.
//
// The screen exists so a user can answer "why did I get told about this" and
// "what else would I be told about". That is why a rule's row shows the
// SENTENCE it would write rather than its match condition: a nested boolean
// tree teaches nobody anything, and the plain summary is the thing the user
// will actually read when it fires.
//
// A rule that failed to load is listed beside the working ones, with its
// error. A file that half-loads is the worst outcome — the Agent starts, the
// list looks normal, and the rule someone relied on is simply not there.

import { useMemo, useState } from "react";
import type { AgentClient } from "../../contracts/types";
import {
  EmptyRows, FilterChips, FilterInput, Page, PageHeader, PageTabs, StatRow,
} from "../../ui/page";
import { DataTable } from "../../ui/composites";
import { RiskBadge } from "../../ui/primitives";
import { Icon } from "../../ui/icons";

/** One row of `rules.list`. */
export interface RuleRow {
  id: string;
  enabled: boolean;
  mode: string | null;
  category?: string | null;
  severity?: number;
  alert_category?: string;
  confidence?: string | null;
  what?: string | null;
  suppressed?: number;
  created_by?: string | null;
  error?: string | null;
  agent?: AgentClient | null;
}

export interface RulesViewProps {
  rules: readonly RuleRow[];
  agent?: AgentClient | null;
  error?: string | null;
}

const TABS = [
  { id: "all", label: "All", match: () => true },
  { id: "alert", label: "Alerting", match: (r: RuleRow) => r.mode === "alert" },
  {
    id: "label",
    label: "Pre-label",
    match: (r: RuleRow) => r.mode === "label_candidate",
  },
  { id: "broken", label: "Did not load", match: (r: RuleRow) => !!r.error },
] as const;

const SOURCES = [
  { id: "builtin", label: "Built-in", icon: <Icon name="ShieldCheck" size={14} /> },
  { id: "copilot", label: "Copilot", icon: <Icon name="Sparkles" size={14} /> },
];

/** Where a rule came from. Anything the Agent did not attribute is built in. */
export function sourceOf(r: RuleRow): string {
  return r.created_by ? "copilot" : "builtin";
}

/** 1 → FYI, 2–3 → WATCH, 4–5 → ACT NOW, matching alert-schema §1. */
export function riskOf(severity: number | undefined): "FYI" | "WATCH" | "ACT NOW" {
  if (severity === undefined || severity <= 1) return "FYI";
  return severity >= 4 ? "ACT NOW" : "WATCH";
}

export function RulesView({ rules, error, agent }: RulesViewProps) {
  const [replay, setReplay] = useState<any | null>(null);
  const [replayError, setReplayError] = useState("");
  const [replaying, setReplaying] = useState(false);
  const runReplay = async () => {
    if (!agent || replaying) return;
    setReplaying(true);
    try {
      const r = await agent.call<any>("rules.replay", { limit: 100 }, { actor: "human" });
      if (!r.ok) throw new Error(r.error?.message ?? "Replay could not run");
      setReplay(r.output); setReplayError("");
    } catch (e) { setReplayError(e instanceof Error ? e.message : String(e)); }
    finally { setReplaying(false); }
  };
  const [tab, setTab] = useState<string>("all");
  const [sources, setSources] = useState<ReadonlySet<string>>(new Set());
  const [query, setQuery] = useState("");

  const counts = useMemo(
    () => Object.fromEntries(TABS.map((t) => [t.id, rules.filter(t.match).length])),
    [rules],
  );

  const rows = useMemo(() => {
    const tabDef = TABS.find((t) => t.id === tab) ?? TABS[0];
    const needle = query.trim().toLowerCase();
    return rules.filter((r) => {
      if (!tabDef.match(r)) return false;
      if (sources.size > 0 && !sources.has(sourceOf(r))) return false;
      if (needle && !JSON.stringify(r).toLowerCase().includes(needle)) return false;
      return true;
    });
  }, [rules, tab, sources, query]);

  const broken = rules.filter((r) => r.error).length;

  const toggle = (id: string) =>
    setSources((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  return (
    <Page testId="rules">
      <PageHeader
        title="Rules"
        description="What decides that something becomes an alert. A rule proposes; it never acts on its own."
        aside={
          <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-5)" }}>
            <StatRow
              stats={[
                { value: rules.length - broken, label: "loaded" },
                // Zero broken rules is the good case and still worth showing:
                // the absence of a number would leave a reader unsure whether
                // the check happened.
                { value: broken, label: "did not load", tone: broken > 0 ? "hot" : undefined },
              ]}
            />
            <FilterInput value={query} onChange={setQuery} label="Filter rules" />
          </div>
        }
      />

      <section aria-label="Replay recent events" style={{ marginBottom: "var(--sp-4)", padding: "var(--sp-3)", border: "1px solid var(--line)", borderRadius: "var(--r-2)" }}>
        <strong className="t-body">Test these rules against recent retained events</strong>
        <p className="t-meta" style={{ color: "var(--mut)" }}>Replay uses a bounded local sample. Results are temporary and do not create alerts or change event history. Imported IOC matches are labeled with their trust state and never become assessment results.</p>
        <button onClick={() => void runReplay()} disabled={!agent || replaying} data-testid="run-rules-replay">{replaying ? "Replaying…" : "Replay recent events"}</button>
        {replayError ? <p role="alert" className="t-meta" style={{ color: "var(--hot)" }}>{replayError}</p> : null}
        {replay ? <div data-testid="rules-replay-result" aria-live="polite" style={{ marginTop: "var(--sp-2)" }}>
          <p className="t-meta" style={{ color: "var(--mut)" }}>{replay.generated_alert_count} alerts from {replay.event_count} events · run {replay.run_id}</p>
          {replay.list_rule_count && replay.list_evaluation === "partial" ? <p className="t-meta" style={{ color: "var(--warn)" }}>Some named-list rules were skipped because their lists are missing. The alert count covers {replay.evaluated_rule_count ?? "the evaluated"} rules.</p> : null}
          {replay.list_rule_count && replay.list_evaluation === "unavailable" ? <p className="t-meta" data-testid="list-replay-unavailable" style={{ color: "var(--warn)" }}>{replay.list_rule_count} rule{replay.list_rule_count === 1 ? "" : "s"} depend on named lookup lists that are missing on this Agent. Those rules were not evaluated; the alert count covers {replay.evaluated_rule_count ?? "the remaining"} other rules.</p> : null}
          {replay.input_truncated || replay.output_truncated ? <p className="t-meta" style={{ color: "var(--warn)" }}>This replay was bounded; review the run status before interpreting the sample.</p> : null}
          {replay.correlation_rule_count && replay.correlation_evaluation === "partial" ? <p className="t-meta" style={{ color: "var(--warn)" }}>{replay.correlation_skipped_event_count} event{replay.correlation_skipped_event_count === 1 ? "" : "s"} had missing or out-of-order times, so timed rules were only partly checked.</p> : null}
          {replay.correlation_rule_count && replay.correlation_evaluation === "applied" ? <p className="t-meta" style={{ color: "var(--mut)" }}>{replay.correlation_rule_count} timed rules checked within this sample.</p> : null}
          {replay.correlation_rule_count && replay.correlation_evaluation !== "applied" && replay.correlation_evaluation !== "partial" ? <p className="t-meta" style={{ color: "var(--warn)" }}>{replay.correlation_rule_count} timed rules were not checked by this Agent.</p> : null}
          {replay.content_matches?.available ? <p className="t-meta" data-testid="ioc-preview" style={{ color: "var(--warn)" }}>{replay.content_matches.trust === "verified" ? "Verified" : "Unverified"} IOC preview: {replay.content_matches.match_count} {replay.content_matches.match_count === 1 ? "match" : "matches"} across {replay.content_matches.matched_event_count} retained event{replay.content_matches.matched_event_count === 1 ? "" : "s"} · not an alert or assessment result.{replay.content_matches.truncated ? " Match details were capped." : ""}</p> : replay.content_matches?.reason ? <p className="t-meta" data-testid="ioc-preview-unavailable" style={{ color: "var(--mut)" }}>{replay.content_matches.reason}</p> : null}
          {replay.alerts?.map((a: any) => <p key={a.id} className="t-body" style={{ color: "var(--ink)" }}>{a.severity} · {a.what}</p>)}
          {replay.alerts?.length === 0 ? <p className="t-meta" style={{ color: "var(--dim)" }}>No evaluated rule matched this sample.</p> : null}
        </div> : null}
      </section>

      <PageTabs
        tabs={TABS.map((t) => ({ id: t.id, label: t.label, count: counts[t.id] ?? 0 }))}
        activeId={tab}
        onSelect={setTab}
        label="Rule filter"
      />

      <FilterChips label="Source" chips={SOURCES} active={sources} onToggle={toggle} />

      {error ? (
        <p className="t-body" data-testid="rules-error" style={{ color: "var(--warn)" }}>
          {error}
        </p>
      ) : rows.length === 0 ? (
        <EmptyRows filtered={rules.length > 0} what="rules" />
      ) : (
        <DataTable
          caption="Detection rules"
          rows={rows}
          rowKey={(r) => r.id}
          columns={[
            {
              key: "id",
              title: "ID",
              cell: (r: RuleRow) => (
                <span className="t-code" style={{ color: "var(--mut)" }}>{r.id}</span>
              ),
            },
            {
              key: "mode",
              title: "Mode",
              cell: (r: RuleRow) =>
                r.error ? (
                  <span style={{ color: "var(--hot)" }}>did not load</span>
                ) : r.mode === "label_candidate" ? (
                  "Pre-label"
                ) : (
                  "Alert"
                ),
            },
            {
              key: "risk",
              title: "Risk",
              cell: (r: RuleRow) =>
                r.error ? <span style={{ color: "var(--dim)" }}>—</span>
                  : <RiskBadge level={riskOf(r.severity)} />,
            },
            {
              key: "what",
              title: "What it would say",
              // The sentence, or the REASON it did not load. Both are what a
              // reader came for; neither is the match condition.
              cell: (r: RuleRow) =>
                r.error ? (
                  <span style={{ color: "var(--hot)" }}>{r.error}</span>
                ) : (
                  <span style={{ color: "var(--mut)" }}>{r.what ?? "—"}</span>
                ),
            },
            {
              key: "suppressed",
              title: "Suppressed",
              cell: (r: RuleRow) => (
                <span style={{ fontVariantNumeric: "tabular-nums", color: "var(--dim)" }}>
                  {r.suppressed ?? 0}
                </span>
              ),
            },
          ]}
        />
      )}
    </Page>
  );
}
