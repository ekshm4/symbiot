// The audit viewer — `audit-viewer`.
//
// READ-ONLY IS A SECURITY PROPERTY HERE, NOT A UI PREFERENCE. An audit log a
// user can edit is not an audit log: the moment a record can be changed, every
// record becomes an assertion rather than evidence, and the one artefact that
// could have answered "what did the AI actually do on my machine" answers
// nothing.
//
// It is enforced in three places, so no single mistake removes it:
//
// 1. The Agent. `tool-api.md` §1, on `audit.query`: "read-only; no delete/edit
//    method exists", and `storage-api.md`: the `audit` table is "append-only;
//    no update/delete API exists".
// 2. The type. `ActionsAgent` (types.ts) names `auditQuery` and `auditVerify`
//    and nothing else for the log. There is no method on it this component
//    could call to change a record, so a mutation could not be written here
//    even by someone trying.
// 3. This component's props. There is no `onEdit`, `onDelete`, `onRedact` or
//    `onChange`, and `AuditViewProps` is the whole surface. `Export` writes a
//    FILE through the host's save dialog; it does not touch the log.
//
// `AuditView.test.tsx`'s `read_only` block operates every control the view
// renders and asserts the fake Agent recorded zero writes, then scans this
// file for the method names a mutation would have to use.
//
// P5 applies to every column. A record's `subject` is a tool name, a path or a
// DNS question — attacker-chosen text, quoted into the one view a person reads
// when they already suspect something. It renders as text.

import { useCallback, useEffect, useState } from "react";
import { Button, Chip, EmptyState } from "../../ui/components";
import { Panel } from "../../ui/primitives";
import {
  AUDIT_PAGE_SIZE, CHAIN_BROKEN, CHAIN_EMPTY, CHAIN_OK, auditWho, outcomeText,
} from "./format";
import { AUDIT_KINDS } from "./types";
import type {
  ActionsAgent, ActorType, AuditKind, AuditQuery, AuditRecord,
  ChainStatus, SaveDialog, ViewMode,
} from "./types";

export const AUDIT_TITLE = "AUDIT — WHAT HAPPENED ON THIS MACHINE";
export const EMPTY_AUDIT_TEXT = "No audit records match these filters.";
export const VERIFY_LABEL = "Verify";
export const EXPORT_LABEL = "Export";
export const NEXT_PAGE = "Next page";
export const PREV_PAGE = "Previous page";
export const TEXT_FILTER_LABEL = "Filter audit records by text";
export const FROM_LABEL = "From";
export const TO_LABEL = "To";
export const EXPORT_FILENAME = "symbiot-audit.json";

/** The actor types the filter offers (action-schema §4). */
export const FILTER_ACTOR_TYPES: readonly ActorType[] = [
  "human", "copilot", "operator", "coding_agent", "rule", "module",
  "remote_human", "remote_operator", "system",
];

export interface AuditViewProps {
  agent: ActionsAgent;
  mode?: ViewMode;
  /** Where Export writes. Absent means the host offers no save dialog. */
  save?: SaveDialog;
  onError?: (err: unknown) => void;
}

interface Filters {
  actor_type: ActorType | null;
  kind: AuditKind | null;
  from: string;
  to: string;
  text: string;
}

const NO_FILTERS: Filters = {
  actor_type: null, kind: null, from: "", to: "", text: "",
};

export function AuditView({ agent, mode = "simple", save, onError }: AuditViewProps) {
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [page, setPage] = useState(0);
  const [records, setRecords] = useState<AuditRecord[]>([]);
  const [total, setTotal] = useState(0);
  const [hasNext, setHasNext] = useState(false);
  const [chain, setChain] = useState<ChainStatus | null>(null);

  const query = useCallback((): AuditQuery => ({
    actor_type: filters.actor_type,
    kind: filters.kind,
    time: filters.from && filters.to
      ? { from: filters.from, to: filters.to }
      : null,
    text: filters.text || null,
    limit: AUDIT_PAGE_SIZE,
    cursor: page === 0 ? null : String(page * AUDIT_PAGE_SIZE),
  }), [filters, page]);

  useEffect(() => {
    let live = true;
    void agent.auditQuery(query()).then(
      (p) => {
        if (!live) return;
        setRecords(p.items);
        setTotal(p.total ?? p.items.length);
        setHasNext(p.cursor !== null);
      },
      (err: unknown) => onError?.(err),
    );
    return () => {
      live = false;
    };
  }, [agent, query, onError]);

  // A filter change goes back to page 1. Keeping the page number would show an
  // empty page over a filtered set and read as "nothing happened".
  const setFilter = (patch: Partial<Filters>) => {
    setFilters((f) => ({ ...f, ...patch }));
    setPage(0);
  };

  const onVerify = () => {
    void agent.auditVerify().then(setChain, (err: unknown) => onError?.(err));
  };

  const onExport = () => {
    // behaviour 5: "Export saves the FILTERED records as JSON". The filtered
    // set, not the whole log — exporting everything from a filtered view would
    // hand somebody a file that is not what they were looking at.
    void save
      ?.save(EXPORT_FILENAME, JSON.stringify(records, null, 2))
      .catch((err: unknown) => onError?.(err));
  };

  return (
    <Panel
      title={AUDIT_TITLE}
      actions={
        <>
          <span data-slot="verify">
            <Button onClick={onVerify} tone="info">{VERIFY_LABEL}</Button>
          </span>
          {save ? (
            <span data-slot="export">
              <Button onClick={onExport} tone="neutral">{EXPORT_LABEL}</Button>
            </span>
          ) : null}
        </>
      }
    >
      <div data-testid="audit-view" style={{ display: "grid", gap: "var(--sp-3)" }}>
        {/* ---------------------------------------------------- filters (2) */}
        <div data-testid="audit-filters" style={{ display: "grid", gap: "var(--sp-2)" }}>
          <div
            data-testid="filter-actor-types"
            style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}
          >
            {FILTER_ACTOR_TYPES.map((t) => (
              <Chip
                key={t}
                selected={filters.actor_type === t}
                onToggle={() =>
                  setFilter({ actor_type: filters.actor_type === t ? null : t })
                }
              >
                {t}
              </Chip>
            ))}
          </div>

          <div
            data-testid="filter-kinds"
            style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}
          >
            {AUDIT_KINDS.map((k) => (
              <Chip
                key={k}
                selected={filters.kind === k}
                onToggle={() => setFilter({ kind: filters.kind === k ? null : k })}
              >
                {k}
              </Chip>
            ))}
          </div>

          <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
            <input
              aria-label={FROM_LABEL}
              value={filters.from}
              onChange={(e) => setFilter({ from: e.target.value })}
              className="t-code"
              style={inputStyle}
            />
            <input
              aria-label={TO_LABEL}
              value={filters.to}
              onChange={(e) => setFilter({ to: e.target.value })}
              className="t-code"
              style={inputStyle}
            />
            <input
              aria-label={TEXT_FILTER_LABEL}
              value={filters.text}
              onChange={(e) => setFilter({ text: e.target.value })}
              className="t-body"
              style={{ ...inputStyle, flex: 1 }}
            />
          </div>
        </div>

        {/* ------------------------------------------------- verify (3) */}
        {chain ? <ChainResult status={chain} /> : null}

        {/* --------------------------------------------------- rows (1) */}
        {records.length === 0 ? (
          <EmptyState title={EMPTY_AUDIT_TEXT} />
        ) : (
          <ol
            data-testid="audit-rows"
            style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-1)" }}
          >
            {records.map((rec) => (
              <AuditRow
                key={rec.id}
                record={rec}
                mode={mode}
                broken={chain && !chain.ok && chain.broken_id === rec.id ? chain.reason : null}
              />
            ))}
          </ol>
        )}

        {/* --------------------------------------------------- paging (2) */}
        <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-3)", flexWrap: "wrap" }}>
          <span data-slot="prev-page">
            <Button onClick={() => setPage((p) => Math.max(0, p - 1))} disabled={page === 0}>
              {PREV_PAGE}
            </Button>
          </span>
          <span data-slot="next-page">
            <Button onClick={() => setPage((p) => p + 1)} disabled={!hasNext}>
              {NEXT_PAGE}
            </Button>
          </span>
          <span className="t-meta" data-testid="audit-paging" style={{ color: "var(--mut)" }}>
            {pagingText(page, records.length, total)}
          </span>
        </div>
      </div>
    </Panel>
  );
}

const inputStyle = {
  minHeight: "var(--hit-min)",
  padding: "0 var(--sp-2)",
  borderRadius: "var(--r-sm)",
  border: "1px solid var(--ln)",
  background: "var(--bg)",
  color: "var(--ink)",
} as const;

export function pagingText(page: number, shown: number, total: number): string {
  const first = page * AUDIT_PAGE_SIZE + (shown === 0 ? 0 : 1);
  const last = page * AUDIT_PAGE_SIZE + shown;
  return `${first}–${last} of ${total} · ${AUDIT_PAGE_SIZE} per page`;
}

interface AuditRowProps {
  record: AuditRecord;
  mode: ViewMode;
  /** Which half of the chain failed on THIS record, if any. */
  broken: "content" | "link" | null;
}

/**
 * One row: "<time> · <who> · <what> · <result>" (behaviour 1).
 *
 * There is nothing interactive in it. A row with an action menu is how an
 * audit viewer grows a "hide this" and then a "remove this", and the test for
 * behaviour 4 asserts the row contains no button, link or input at all.
 */
function AuditRow({ record, mode, broken }: AuditRowProps) {
  return (
    <li
      data-testid="audit-row"
      data-record-id={record.id}
      data-actor-type={record.actor.type}
      data-kind={record.kind}
      data-broken={broken ?? ""}
      style={{
        display: "grid", gap: "var(--sp-1)", padding: "var(--sp-2)",
        borderRadius: "var(--r-sm)",
        border: `1px solid ${broken ? "var(--hot)" : "var(--ln-soft)"}`,
        background: broken ? "var(--hot-bg)" : "transparent",
      }}
    >
      <div className="t-meta" style={{ color: "var(--ink)" }}>
        <span data-testid="row-time" style={{ color: "var(--mut)" }}>{record.at}</span>
        {" · "}
        {/* An AI actor carries its model here, because "which model did this"
            is the question this log exists to answer. */}
        <span data-testid="row-who">{auditWho(record.actor)}</span>
        {" · "}
        <span data-testid="row-what">{record.subject}</span>
        {" · "}
        <span
          data-testid="row-result"
          style={{ color: record.outcome.kind === "ok" ? "var(--ok)" : "var(--hot)" }}
        >
          {outcomeText(record.outcome)}
        </span>
      </div>
      {mode === "pro" ? (
        <code className="t-code" data-testid="row-hash"
              style={{ color: "var(--dim)", wordBreak: "break-all" }}>
          {`${record.id} · ${record.hash.slice(0, 16)}…`}
        </code>
      ) : null}
    </li>
  );
}

export interface ChainResultProps {
  status: ChainStatus;
}

/**
 * behaviour 3: "shows ✓ or the first broken record in hot color".
 *
 * A ✓ is shown ONLY when records were actually checked. `checked === 0` gets
 * "nothing to verify" instead, because a tick over an empty log is the exact
 * shape of a vacuous pass: it reports success having observed nothing, and the
 * reader takes it as proof their history is intact.
 */
export function ChainResult({ status }: ChainResultProps) {
  if (status.ok && status.checked === 0) {
    return (
      <p className="t-label" data-testid="chain-result" data-chain="empty"
         style={{ margin: 0, color: "var(--mut)" }}>
        {CHAIN_EMPTY}
      </p>
    );
  }
  if (status.ok) {
    return (
      <p className="t-label" data-testid="chain-result" data-chain="ok"
         style={{ margin: 0, color: "var(--ok)" }}>
        {`${CHAIN_OK} · ${status.checked} records`}
      </p>
    );
  }
  return (
    <p
      className="t-label"
      data-testid="chain-result"
      data-chain="broken"
      data-broken-id={status.broken_id}
      data-broken-reason={status.reason}
      // Hot, because a broken chain means the record someone is about to read
      // is no longer evidence of anything.
      style={{ margin: 0, color: "var(--hot)" }}
    >
      {`${CHAIN_BROKEN} ${status.broken_id} · ${brokenReasonText(status.reason)}`}
    </p>
  );
}

export function brokenReasonText(reason: "content" | "link"): string {
  return reason === "content"
    ? "this record's contents no longer match its hash — it was altered"
    : "this record does not follow the one before it — records were removed or reordered";
}
