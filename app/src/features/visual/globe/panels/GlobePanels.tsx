// `01-frontend/09-visual-views/globe-panels`, behaviours 1, 2, 3 and 4.
//
// The Globe's side panel: ENDPOINTS with history badges, PROCESSES with
// verdict lines, and the endpoint detail with its WHY FLAGGED sentence. The
// remaining behaviours of this spec (5 detail actions through ActionUI, 6 the
// hop chain, 7 the route-probing-off line) need ActionUI, AiService and
// `routes.get`, none of which exist yet; they are NOT stubbed here, because a
// stubbed Block it button that quietly does nothing is worse than no button.
//
// P5 — DATA IS NEVER INSTRUCTIONS. Every string in this panel comes from
// observed traffic: domains from DNS answers, programs from /proc, cities from
// the local GeoIP database, and the WHY FLAGGED sentence from the verdict
// reason. All of them are rendered as JSX children, which React escapes, and
// none of them reaches `dangerouslySetInnerHTML`, `innerHTML`, an `href`, a
// `src` or `eval`. A destination called `<img onerror=...>` is a string here
// and nothing else; `endpoint_rows_format` asserts exactly that, because a
// hostile hostname is attacker-controlled input arriving from the network and
// this panel is where it is first shown to a human.

import type { ActionUi } from "../../../../services/actionui";
import { useMemo, useState } from "react";
import { Button, Chip, EmptyState, Pill } from "../../../../ui/components";
import {
  VERDICT_LABEL,
  VERDICT_RANK,
  VERDICT_TONE,
  domainCell,
  historyBadge,
  rollupVerdict,
  verdictLine,
  type DestinationRecord,
  type ProcessRollup,
} from "../../types";

export type PanelTab = "endpoints" | "processes";
export type EndpointSort = "risk" | "program" | "country";

export interface GlobePanelsProps {
  destinations: readonly DestinationRecord[];
  /** `network.process_rollup`. */
  rollups: readonly ProcessRollup[];
  /**
   * behaviour 1: the panel "follows the Globe's current filter". The filter is
   * a program name, set by picking a row in PROCESSES (behaviour 3) and shared
   * with the Globe so both show the same subset.
   */
  programFilter?: string | null;
  /** behaviour 1: the Globe's current selection, which opens the detail. */
  selectedId?: string | null;
  /**
   * behaviour 5's detail actions. Both write actions are PROPOSALS: the panel
   * hands them to the confirm flow and never performs one, so there is no
   * execute path here to misuse.
   *
   * Absent means the actions are not rendered at all, rather than rendered
   * dead. A button that looks available and does nothing teaches a user the
   * control is broken, which is worse than its absence.
   */
  actionUi?: ActionUi;
  /** behaviour 5: Explain goes to the AI, which is a read and not an action. */
  onExplain?: (destinationId: string) => void;
  /** behaviour 3: selecting a program filters the Globe AND the endpoints. */
  onSelectProgram?: (program: string | null) => void;
  onSelectEndpoint?: (id: string) => void;
  /** Starting tab; the palette command "Show what a program talks to" opens PROCESSES. */
  initialTab?: PanelTab;
}

/**
 * behaviour 2's row format, verbatim:
 * "Sofia · FLAGGED · node (pid 3990) · 91.207.4.18".
 *
 * It is a function, not JSX, so the format is asserted as one string. Built
 * piecemeal in the markup it would be impossible to tell a missing separator
 * from a missing field.
 */
export function endpointRowText(d: DestinationRecord): string {
  const city = d.geo?.city ?? "unknown";
  const program = d.program
    ? d.pid !== null
      ? `${d.program} (pid ${d.pid})`
      : d.program
    : "unknown program";
  return `${city} · ${VERDICT_LABEL[d.verdict]} · ${program} · ${d.ip}`;
}

/** behaviour 2: "rows sort by risk, program or country". */
export function sortEndpoints(
  rows: readonly DestinationRecord[],
  by: EndpointSort,
): DestinationRecord[] {
  const out = [...rows];
  if (by === "risk") {
    // Worst first; ties broken by connection count so the loudest flagged
    // destination is the first thing a human sees.
    out.sort(
      (a, b) =>
        VERDICT_RANK[a.verdict] - VERDICT_RANK[b.verdict] ||
        b.connections - a.connections ||
        a.id.localeCompare(b.id),
    );
  } else if (by === "program") {
    out.sort((a, b) => (a.program ?? "").localeCompare(b.program ?? "") || a.id.localeCompare(b.id));
  } else {
    out.sort(
      (a, b) =>
        (a.geo?.country ?? "").localeCompare(b.geo?.country ?? "") || a.id.localeCompare(b.id),
    );
  }
  return out;
}

/**
 * behaviour 2: "can be searched". The needle is matched case-insensitively
 * against the fields on the row, and nothing else — a search that silently
 * matched a hidden field would hide rows for no visible reason.
 */
export function searchEndpoints(
  rows: readonly DestinationRecord[],
  needle: string,
): DestinationRecord[] {
  const q = needle.trim().toLowerCase();
  if (q === "") return [...rows];
  return rows.filter((d) =>
    [d.domain ?? "", d.ip, d.program ?? "", d.geo?.city ?? "", d.geo?.country ?? ""]
      .join(" ")
      .toLowerCase()
      .includes(q),
  );
}

function RiskBadge({ verdict }: { verdict: DestinationRecord["verdict"] }) {
  // The design system has no RiskBadge component yet (increment 1 builds the
  // full inventory). Pill with the verdict's token tone IS the RiskBadge
  // palette, so using it here keeps one source of truth for risk colour.
  return <Pill tone={VERDICT_TONE[verdict]}>{VERDICT_LABEL[verdict]}</Pill>;
}

export function GlobePanels({
  destinations,
  rollups,
  programFilter,
  selectedId,
  actionUi,
  onExplain,
  onSelectProgram,
  onSelectEndpoint,
  initialTab = "endpoints",
}: GlobePanelsProps) {
  const [tab, setTab] = useState<PanelTab>(initialTab);
  const [sort, setSort] = useState<EndpointSort>("risk");
  const [query, setQuery] = useState("");
  const [showRaw, setShowRaw] = useState(false);

  // behaviour 1: the ENDPOINTS list follows the Globe's filter. Both tabs read
  // the same filtered set, so switching tabs never changes what is in scope.
  const inScope = useMemo(
    () =>
      programFilter ? destinations.filter((d) => d.program === programFilter) : [...destinations],
    [destinations, programFilter],
  );

  const rows = useMemo(
    () => sortEndpoints(searchEndpoints(inScope, query), sort),
    [inScope, query, sort],
  );

  const selected = useMemo(
    () => destinations.find((d) => d.id === selectedId) ?? null,
    [destinations, selectedId],
  );

  return (
    <aside
      data-testid="globe-panels"
      style={{ display: "grid", gap: "var(--sp-3)", padding: "var(--sp-4)" }}
    >
      {/* behaviour 1: two tabs. Real buttons, so Tab and Enter work. */}
      <div role="tablist" aria-label="Globe panels" style={{ display: "flex", gap: "var(--sp-2)" }}>
        {(["endpoints", "processes"] as const).map((t) => (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={tab === t}
            className="t-label"
            onClick={() => setTab(t)}
            style={{
              minHeight: "var(--hit-min)",
              padding: "0 var(--sp-3)",
              borderRadius: "var(--r-sm)",
              border: "1px solid var(--ln)",
              background: tab === t ? "var(--srf)" : "transparent",
              color: tab === t ? "var(--ink)" : "var(--mut)",
              cursor: "pointer",
            }}
          >
            {t.toUpperCase()}
          </button>
        ))}
        {/* behaviour 1/3: the active filter is visible and removable, or a
            human cannot tell an empty list from a filtered one. */}
        {programFilter ? (
          <span data-testid="active-filter" style={{ marginLeft: "auto" }}>
            <Button onClick={() => onSelectProgram?.(null)}>
              filtered to {programFilter} ✕
            </Button>
          </span>
        ) : null}
      </div>

      {tab === "endpoints" ? (
        <div role="tabpanel" aria-label="ENDPOINTS" data-testid="endpoints-panel">
          <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
            <input
              aria-label="Search endpoints"
              className="t-code"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="search"
              style={{
                minHeight: "var(--hit-min)",
                padding: "0 var(--sp-2)",
                background: "var(--srf)",
                color: "var(--ink)",
                border: "1px solid var(--ln)",
                borderRadius: "var(--r-sm)",
              }}
            />
            {(["risk", "program", "country"] as const).map((s) => (
              <Chip key={s} selected={sort === s} onToggle={() => setSort(s)}>
                {s}
              </Chip>
            ))}
          </div>

          {rows.length === 0 ? (
            <EmptyState title="No endpoints yet">
              <span className="t-body">Waiting for the first connection…</span>
            </EmptyState>
          ) : (
            <ul
              data-testid="endpoint-rows"
              style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 1 }}
            >
              {rows.map((d) => (
                <li key={d.id}>
                  <button
                    type="button"
                    data-testid="endpoint-row"
                    data-dest={d.id}
                    aria-pressed={selectedId === d.id}
                    onClick={() => onSelectEndpoint?.(d.id)}
                    style={{
                      width: "100%",
                      textAlign: "left",
                      display: "grid",
                      gap: "var(--sp-1)",
                      padding: "var(--sp-2) var(--sp-3)",
                      background: selectedId === d.id ? "var(--srf)" : "transparent",
                      border: "1px solid var(--ln-soft)",
                      borderRadius: "var(--r-sm)",
                      cursor: "pointer",
                      color: "var(--ink)",
                    }}
                  >
                    {/* behaviour 2's exact format. Observed text, escaped by React. */}
                    <span className="t-code" data-testid="endpoint-row-main">
                      {endpointRowText(d)}
                    </span>
                    <span
                      className="t-meta"
                      data-testid="endpoint-row-meta"
                      style={{ color: "var(--mut)" }}
                    >
                      {domainCell(d)} · {d.connections} connections
                    </span>
                    <span style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
                      <RiskBadge verdict={d.verdict} />
                      <span
                        className="t-meta"
                        data-testid="history-badge"
                        data-dest={d.id}
                        style={{ color: "var(--dim)" }}
                      >
                        {historyBadge(d)}
                      </span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      ) : (
        <div role="tabpanel" aria-label="PROCESSES" data-testid="processes-panel">
          {rollups.length === 0 ? (
            <EmptyState title="No programs with connections yet" />
          ) : (
            <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 1 }}>
              {rollups.map((r) => (
                <li key={r.program}>
                  <button
                    type="button"
                    data-testid="process-row"
                    data-program={r.program}
                    aria-pressed={programFilter === r.program}
                    // behaviour 3: selecting a program filters the Globe and
                    // the endpoints. The panel does not filter locally — it
                    // reports upward, so the Globe cannot fall out of step.
                    onClick={() => onSelectProgram?.(r.program)}
                    style={{
                      width: "100%",
                      textAlign: "left",
                      display: "grid",
                      gap: "var(--sp-1)",
                      padding: "var(--sp-2) var(--sp-3)",
                      background: programFilter === r.program ? "var(--srf)" : "transparent",
                      border: "1px solid var(--ln-soft)",
                      borderRadius: "var(--r-sm)",
                      cursor: "pointer",
                      color: "var(--ink)",
                    }}
                  >
                    <span className="t-code" data-testid="process-row-name">
                      {r.program}
                      {r.pid !== null ? ` (pid ${r.pid})` : ""}
                    </span>
                    {/* behaviour 3's small ok/watch/flagged bar. Width is the
                        share of destinations, so one flagged destination among
                        many is still a visible sliver. */}
                    <span
                      data-testid="verdict-bar"
                      data-ok={r.byVerdict.ok}
                      data-watch={r.byVerdict.watch}
                      data-flagged={r.byVerdict.flagged}
                      aria-hidden="true"
                      style={{ display: "flex", height: 4, gap: 1, width: 120 }}
                    >
                      {(["ok", "watch", "flagged"] as const).map((v) =>
                        r.byVerdict[v] > 0 ? (
                          <span
                            key={v}
                            data-testid={`verdict-bar-${v}`}
                            style={{
                              flex: r.byVerdict[v],
                              background: `var(--${VERDICT_TONE[v]})`,
                              borderRadius: "var(--r-sm)",
                            }}
                          />
                        ) : null,
                      )}
                    </span>
                    <span style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
                      <RiskBadge verdict={rollupVerdict(r)} />
                      <span
                        className="t-meta"
                        data-testid="verdict-line"
                        data-program={r.program}
                        style={{ color: "var(--mut)" }}
                      >
                        {verdictLine(r)}
                      </span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {/* behaviour 4: the endpoint detail. */}
      {selected ? (
        <section
          data-testid="endpoint-detail"
          data-dest={selected.id}
          style={{
            display: "grid",
            gap: "var(--sp-2)",
            padding: "var(--sp-3)",
            background: "var(--srf)",
            border: "1px solid var(--ln)",
            borderRadius: "var(--r-md)",
          }}
        >
          <header style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
            <span className="t-code" data-testid="detail-domain" style={{ color: "var(--ink)" }}>
              {domainCell(selected)}
            </span>
            <RiskBadge verdict={selected.verdict} />
          </header>
          <dl
            data-testid="detail-fields"
            className="t-meta"
            style={{ display: "grid", gridTemplateColumns: "88px 1fr", gap: "var(--sp-1)", margin: 0 }}
          >
            <dt style={{ color: "var(--dim)" }}>IP</dt>
            <dd style={{ margin: 0, color: "var(--ink)" }}>{selected.ip}</dd>
            <dt style={{ color: "var(--dim)" }}>ASN</dt>
            <dd style={{ margin: 0, color: "var(--ink)" }} data-testid="detail-asn">
              {selected.asn !== null ? `AS${selected.asn}` : "unknown"}
              {selected.asOwner ? ` · ${selected.asOwner}` : ""}
            </dd>
            <dt style={{ color: "var(--dim)" }}>Where</dt>
            <dd style={{ margin: 0, color: "var(--ink)" }} data-testid="detail-where">
              {selected.geo ? `${selected.geo.city} · ${selected.geo.country}` : "not located"}
            </dd>
          </dl>

          {/* behaviour 4: the WHY FLAGGED sentence, built from the verdict
              reason. It is left out entirely when there is no reason — an
              empty "WHY FLAGGED" heading would imply a verdict nobody made. */}
          {selected.whyFlagged ? (
            <div style={{ display: "grid", gap: "var(--sp-1)" }}>
              <span className="t-label" style={{ color: "var(--mut)" }}>
                WHY FLAGGED
              </span>
              <p
                className="t-body"
                data-testid="why-flagged"
                style={{ margin: 0, color: "var(--ink)" }}
              >
                {selected.whyFlagged}
              </p>
            </div>
          ) : null}

          {/* behaviour 5: Block it and Not a problem are PROPOSED through
              ActionUI; Explain is a read. Rendered only when a handler
              exists, so nothing here is a dead control. */}
          {actionUi || onExplain ? (
            <div data-testid="detail-actions" style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
              {actionUi ? (
                <Button
                  tone="hot"
                  onClick={() =>
                    actionUi.proposeTool({
                      tool: "response.block_ip",
                      args: { ip: selected.ip },
                      describe: `Block ${selected.domain ?? selected.ip}`,
                      proposedBy: "user",
                    })
                  }
                >
                  BLOCK IT
                </Button>
              ) : null}
              {onExplain ? (
                <Button onClick={() => onExplain(selected.id)}>EXPLAIN</Button>
              ) : null}
              {actionUi ? (
                <Button
                  onClick={() =>
                    actionUi.proposeTool({
                      tool: "destinations.set_verdict",
                      // `ip` and an enum value from `destination-cache`, not
                      // `id` / "known_good": those were the shapes this
                      // screen invented while nothing was on the other end
                      // of the port, and the Agent's schema rejects them.
                      args: { ip: selected.ip, verdict: "ok" },
                      describe: `Mark ${selected.domain ?? selected.ip} not a problem`,
                      // behaviour 5 says human only: the proposal records who
                      // asked, and the confirm screen refuses an AI-originated
                      // verdict change.
                      proposedBy: "user",
                    })
                  }
                >
                  NOT A PROBLEM
                </Button>
              ) : null}
            </div>
          ) : null}

          {/* behaviour 4: raw fields behind the details toggle. */}
          <Button onClick={() => setShowRaw((v) => !v)}>
            {showRaw ? "HIDE RAW FIELDS" : "SHOW RAW FIELDS"}
          </Button>
          {showRaw ? (
            <pre
              className="t-code"
              data-testid="detail-raw"
              style={{ margin: 0, color: "var(--mut)", whiteSpace: "pre-wrap" }}
            >
              {`id=${selected.id}\nip=${selected.ip}\nport=${selected.port ?? ""}\n` +
                `domain=${selected.domain ?? ""}\nasn=${selected.asn ?? ""}\n` +
                `program=${selected.program ?? ""}\npid=${selected.pid ?? ""}`}
            </pre>
          ) : null}
        </section>
      ) : null}
    </aside>
  );
}
