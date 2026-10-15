// The audit log — every action, confirmation and AI call, append-only.
//
// The chain status is in the TITLE, not buried at the bottom, because it is
// the only thing that makes the rest of the page worth reading: a log nobody
// can verify is a list of claims. When it fails, the chip says which half
// broke and where, since "the chain is broken" without a record id leaves a
// reader with a whole log to search.

import { useMemo, useState } from "react";
import {
  EmptyRows, FilterChips, FilterInput, Page, PageHeader, PageTabs, StatusChip,
} from "../../ui/page";
import { DataTable } from "../../ui/composites";
import { Icon } from "../../ui/icons";
import type { AuditRecord, ChainStatus } from "../actions/types";

export interface AuditViewProps {
  records: readonly AuditRecord[];
  chain: ChainStatus | null;
  /** Null while the first read is in flight; an error message when it failed. */
  error?: string | null;
}

/** The tabs the design shows, and what each one keeps. */
const TABS = [
  { id: "all", label: "All", match: () => true },
  {
    id: "confirmations",
    label: "Confirmations",
    match: (r: AuditRecord) => /confirm/i.test(r.kind),
  },
  {
    id: "ai",
    label: "AI & remote calls",
    match: (r: AuditRecord) => /ai|remote/i.test(r.kind),
  },
  {
    id: "denied",
    label: "Blocked & denied",
    match: (r: AuditRecord) =>
      r.outcome.kind === "denied" || r.outcome.kind === "failed" ||
      /denied|refused/i.test(r.kind),
  },
] as const;

const ACTORS = [
  { id: "human", label: "You", icon: <Icon name="ShieldCheck" size={14} /> },
  { id: "system", label: "Symbiot", icon: <Icon name="Lock" size={14} /> },
  { id: "operator", label: "Operator", icon: <Icon name="Sparkles" size={14} /> },
  { id: "rule", label: "Rules", icon: <Icon name="ShieldCheck" size={14} /> },
];

/** The actor TYPE, which is what the record stores before the colon. */
export function actorKind(actor: AuditRecord["actor"]): string {
  const id = typeof actor === "string" ? actor : (actor?.id ?? actor?.type ?? "");
  return String(id).split(":")[0];
}

export function actorLabel(actor: AuditRecord["actor"]): string {
  if (typeof actor === "string") return actor;
  return actor?.display || actor?.id || actor?.type || "unknown";
}

/** Just the clock part of an ISO timestamp — the design's `20:03:40`. */
export function clockOf(at: string): string {
  const m = /T(\d{2}:\d{2}:\d{2})/.exec(at);
  return m ? m[1] : at;
}

export function AuditView({ records, chain, error }: AuditViewProps) {
  const [tab, setTab] = useState<string>("all");
  const [actors, setActors] = useState<ReadonlySet<string>>(new Set());
  const [query, setQuery] = useState("");

  const counts = useMemo(
    () =>
      Object.fromEntries(TABS.map((t) => [t.id, records.filter(t.match).length])),
    [records],
  );

  const rows = useMemo(() => {
    const tabDef = TABS.find((t) => t.id === tab) ?? TABS[0];
    const needle = query.trim().toLowerCase();
    return records.filter((r) => {
      if (!tabDef.match(r)) return false;
      // No chips selected means no actor filter — not "none of them". A row
      // of toggles that hides everything until one is pressed reads as an
      // empty log.
      if (actors.size > 0 && !actors.has(actorKind(r.actor))) return false;
      if (needle && !JSON.stringify(r).toLowerCase().includes(needle)) return false;
      return true;
    });
  }, [records, tab, actors, query]);

  const toggle = (id: string) =>
    setActors((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  return (
    <Page testId="audit">
      <PageHeader
        title="Audit log"
        description="Every action, confirmation and AI call — append-only, each entry hashed with the one before it."
        chip={<ChainChip chain={chain} />}
        aside={<FilterInput value={query} onChange={setQuery} label="Filter audit rows" />}
      />

      <PageTabs
        tabs={TABS.map((t) => ({ id: t.id, label: t.label, count: counts[t.id] ?? 0 }))}
        activeId={tab}
        onSelect={setTab}
        label="Audit filter"
      />

      <FilterChips label="Actor" chips={ACTORS} active={actors} onToggle={toggle} />

      {error ? (
        <p className="t-body" data-testid="audit-error" style={{ color: "var(--warn)" }}>
          {error}
        </p>
      ) : rows.length === 0 ? (
        <EmptyRows
          filtered={records.length > 0}
          what="entries"
        />
      ) : (
        <DataTable
          caption="Audit log"
          rows={rows}
          rowKey={(r) => r.id}
          columns={[
            {
              key: "at",
              title: "Time",
              cell: (r: AuditRecord) => (
                <span className="t-code" style={{ color: "var(--mut)" }}>
                  {clockOf(r.at)}
                </span>
              ),
            },
            {
              key: "actor",
              title: "Actor",
              cell: (r: AuditRecord) => actorLabel(r.actor),
            },
            { key: "kind", title: "Kind", cell: (r: AuditRecord) => r.kind },
            {
              key: "subject",
              title: "Subject",
              cell: (r: AuditRecord) => (
                <span className="t-code" style={{ color: "var(--mut)" }}>{r.subject}</span>
              ),
            },
            {
              key: "outcome",
              title: "Outcome",
              cell: (r: AuditRecord) => <Outcome value={r.outcome} />,
            },
          ]}
        />
      )}
    </Page>
  );
}

function ChainChip({ chain }: { chain: ChainStatus | null }) {
  if (chain === null) {
    return <StatusChip tone="warn">chain not checked</StatusChip>;
  }
  if (chain.ok) {
    // `checked` is in the words, because a tick over an EMPTY log proves
    // nothing — and a verifier whose only answer is a tick is worse than
    // none: it is a false assurance about the one log that is evidence.
    return (
      <StatusChip tone="ok" icon={<Icon name="ShieldCheck" size={13} />}>
        {chain.checked === 0
          ? "nothing to verify yet"
          : `hash chain verified · ${chain.checked} entries`}
      </StatusChip>
    );
  }
  return (
    <StatusChip tone="hot">
      {`chain broken at ${chain.broken_id} (${chain.reason}) · ${chain.checked} verified`}
    </StatusChip>
  );
}

function Outcome({ value }: { value: AuditRecord["outcome"] }) {
  const color = value.kind === "ok" ? "var(--ok)" : "var(--hot)";
  // The CODE, when there is one. "denied" alone tells a reader nothing they
  // can act on; "denied · DENIED_BY_PROFILE" says which setting to change.
  const detail = value.kind === "ok" ? "" : ` · ${value.code}`;
  return <span style={{ color }}>{value.kind}{detail}</span>;
}
