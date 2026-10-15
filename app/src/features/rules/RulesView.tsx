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
}

export interface RulesViewProps {
  rules: readonly RuleRow[];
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

export function RulesView({ rules, error }: RulesViewProps) {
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
