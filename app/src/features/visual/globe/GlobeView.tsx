// The Globe screen — the design's two-pane layout.
//
// Left: the endpoints this session, as cards with their country, their state
// and what reached them. Right: the map, with a Map / 3D globe toggle, the
// counters, the legend, and the promise that the geolocation is local.
//
// Ported from `design/prototype.js`'s globe page. The 3D mode is the existing
// `Globe.tsx` (an orthographic sphere is what it already draws, and its
// behaviours are spec'd and tested); the map mode is `WorldMap.tsx`.
//
// The honest part: with no GeoIP database nothing has a location, so the list
// is the whole screen's content and the map shows the world with this machine
// on it and nothing else. The panel says how many are unplaced and why,
// rather than dropping them at 0,0 — which would put every one of them in the
// Gulf of Guinea and read as traffic.

import { useMemo, useState } from "react";
import { Globe } from "./Globe";
import { WorldMap } from "./WorldMap";
import { FilterInput, Page, PageHeader, PageTabs } from "../../../ui/page";
import { Icon } from "../../../ui/icons";
import type { DestinationRecord, GeoStatus, ProcessRollup, Verdict } from "../types";

export interface GlobeViewProps {
  destinations: readonly DestinationRecord[];
  rollups: readonly ProcessRollup[];
  geo: GeoStatus;
  selectedId?: string | null;
  onSelect?: (id: string) => void;
}

const VERDICT_LABEL: Record<Verdict, string> = {
  ok: "OK",
  watch: "Watch",
  flagged: "Flagged",
};

export function GlobeView({
  destinations, rollups, geo, selectedId, onSelect,
}: GlobeViewProps) {
  const [tab, setTab] = useState("eps");
  const [mode, setMode] = useState<"map" | "globe">("map");
  const [query, setQuery] = useState("");

  const flagged = destinations.filter((d) => d.verdict === "flagged").length;
  const placed = destinations.filter((d) => d.geo !== null).length;

  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return destinations;
    return destinations.filter((d) =>
      [d.ip, d.domain, d.program, d.geo?.city, d.geo?.country]
        .filter(Boolean)
        .some((v) => String(v).toLowerCase().includes(q)),
    );
  }, [destinations, query]);

  const shownPrograms = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return rollups;
    return rollups.filter((r) => r.program.toLowerCase().includes(q));
  }, [rollups, query]);

  return (
    <Page testId="globe-view">
      <PageHeader
        title="Globe"
        description="Everywhere this machine has talked to this session, and what reached each place."
      />

      <div
        style={{
          display: "grid",
          gridTemplateColumns: "minmax(18rem, 22rem) minmax(0, 1fr)",
          gap: "var(--sp-5)",
          alignItems: "start",
        }}
      >
        {/* ---- left: the endpoints */}
        <div style={{ display: "grid", gap: "var(--sp-3)", minWidth: 0 }}>
          <PageTabs
            tabs={[
              { id: "eps", label: "Endpoints", count: destinations.length },
              { id: "procs", label: "Processes", count: rollups.length },
            ]}
            activeId={tab}
            onSelect={setTab}
            label="Globe list"
          />
          <FilterInput
            value={query}
            onChange={setQuery}
            placeholder="Search city, program, IP"
            label="Search endpoints"
          />

          {tab === "eps" ? (
            <ul
              data-testid="endpoint-list"
              style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
            >
              {shown.length === 0 ? (
                <li className="t-body" style={{ color: "var(--dim)" }}>
                  {destinations.length === 0
                    ? "Nothing yet. The first connection appears here."
                    : "Nothing matches that."}
                </li>
              ) : (
                shown.map((d) => (
                  <li key={d.id}>
                    <EndpointCard
                      d={d}
                      selected={d.id === selectedId}
                      onSelect={onSelect}
                    />
                  </li>
                ))
              )}
            </ul>
          ) : (
            <ul
              data-testid="program-list"
              style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
            >
              {shownPrograms.length === 0 ? (
                <li className="t-body" style={{ color: "var(--dim)" }}>
                  No program has used the network yet.
                </li>
              ) : (
                shownPrograms.map((r) => (
                  <li
                    key={`${r.program}-${r.pid ?? "x"}`}
                    className="card"
                    style={{ display: "grid", gap: 2, padding: "var(--sp-3)" }}
                  >
                    <strong className="t-body" style={{ color: "var(--ink)" }}>
                      {r.program}
                    </strong>
                    <span className="t-meta" style={{ color: "var(--dim)" }}>
                      {r.connections} connection{r.connections === 1 ? "" : "s"}
                      {r.pid !== null ? ` · pid ${r.pid}` : ""}
                    </span>
                  </li>
                ))
              )}
            </ul>
          )}
        </div>

        {/* ---- right: the map */}
        <div style={{ display: "grid", gap: "var(--sp-3)", minWidth: 0 }}>
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              gap: "var(--sp-3)",
              flexWrap: "wrap",
            }}
          >
            <div style={{ display: "grid", gap: 2 }}>
              <h2 className="t-label" style={{ margin: 0, color: "var(--ink)" }}>
                LIVE TRAFFIC — GEOLOCATED BY IP / DNS
              </h2>
              <p className="t-meta" data-testid="globe-counters" style={{ margin: 0, color: "var(--mut)" }}>
                {destinations.length} endpoint{destinations.length === 1 ? "" : "s"} this
                session{flagged > 0 ? ` · ${flagged} flagged` : ""}
              </p>
            </div>
            <div style={{ display: "flex", gap: 2, padding: 2, background: "var(--neutral-bg)", borderRadius: "var(--r-md)" }}>
              {(["map", "globe"] as const).map((m) => (
                <button
                  key={m}
                  type="button"
                  className="t-body press"
                  data-testid={`mode-${m}`}
                  aria-pressed={mode === m}
                  onClick={() => setMode(m)}
                  style={{
                    height: "var(--hit-min)",
                    padding: "0 var(--sp-3)",
                    border: "none",
                    borderRadius: "var(--r-sm)",
                    background: mode === m ? "var(--srf)" : "transparent",
                    color: mode === m ? "var(--ink)" : "var(--mut)",
                    cursor: "pointer",
                    fontWeight: mode === m ? 500 : 400,
                  }}
                >
                  {m === "map" ? "Map" : "3D globe"}
                </button>
              ))}
            </div>
          </div>

          <div className="card" style={{ padding: "var(--sp-3)" }}>
            {mode === "map" ? (
              <WorldMap
                destinations={destinations}
                home={geo.home}
                selectedId={selectedId}
                onSelect={onSelect}
              />
            ) : (
              <Globe
                destinations={destinations}
                geo={geo}
                selectedId={selectedId}
                onSelect={onSelect}
              />
            )}
          </div>

          {/* The legend, and then the two honest notes. */}
          <div style={{ display: "flex", gap: "var(--sp-4)", flexWrap: "wrap", alignItems: "center" }}>
            {(["ok", "watch", "flagged"] as const).map((v) => (
              <span
                key={v}
                className="t-meta"
                style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", color: "var(--mut)" }}
              >
                <span
                  aria-hidden="true"
                  style={{
                    width: 14, height: 2, borderRadius: 2,
                    background:
                      v === "flagged" ? "var(--hot)" : v === "watch" ? "var(--warn)" : "var(--ok)",
                  }}
                />
                {VERDICT_LABEL[v]}
              </span>
            ))}
            <span
              className="t-meta"
              style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", color: "var(--mut)" }}
            >
              <span
                aria-hidden="true"
                style={{
                  width: 8, height: 8, borderRadius: "var(--r-round)",
                  border: "1.5px solid var(--ink)",
                }}
              />
              Home
            </span>
          </div>

          <p
            className="t-meta"
            data-testid="globe-local-note"
            style={{ margin: 0, color: "var(--dim)", display: "flex", gap: "var(--sp-2)", alignItems: "center" }}
          >
            <Icon name="Lock" size={12} />
            geoip is computed locally, no lookup leaves the machine
          </p>

          {placed < destinations.length ? (
            <p
              role="status"
              className="t-meta"
              data-testid="unplaced-note"
              style={{
                margin: 0,
                padding: "var(--sp-2) var(--sp-3)",
                borderRadius: "var(--r-md)",
                background: "var(--warn-bg)",
                color: "var(--warn)",
              }}
            >
              {destinations.length - placed} of {destinations.length} not on the map:
              no GeoIP database is installed, so these addresses have no location.
              They are all in the list.
            </p>
          ) : null}
        </div>
      </div>
    </Page>
  );
}

function EndpointCard({
  d, selected, onSelect,
}: {
  d: DestinationRecord;
  selected: boolean;
  onSelect?: (id: string) => void;
}) {
  const tone =
    d.verdict === "flagged" ? "var(--hot)" : d.verdict === "watch" ? "var(--warn)" : "var(--ok)";
  const bg =
    d.verdict === "flagged" ? "var(--hot-bg)" : d.verdict === "watch" ? "var(--warn-bg)" : "var(--ok-bg)";

  return (
    <button
      type="button"
      className="card press"
      data-testid={`endpoint-${d.id}`}
      onClick={onSelect ? () => onSelect(d.id) : undefined}
      aria-pressed={selected}
      style={{
        display: "grid",
        gap: "var(--sp-2)",
        width: "100%",
        textAlign: "left",
        padding: "var(--sp-3)",
        border: "none",
        font: "inherit",
        cursor: onSelect ? "pointer" : "default",
        outline: selected ? "1px solid var(--brand)" : undefined,
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", justifyContent: "space-between" }}>
        <strong className="t-body" style={{ color: "var(--ink)", minWidth: 0, overflow: "hidden", textOverflow: "ellipsis" }}>
          {/* The city when there is one, else the address — never a guess. */}
          {d.geo?.city ?? d.domain ?? d.ip}
        </strong>
        {d.verdict !== "ok" ? (
          <span
            className="t-meta"
            style={{
              flex: "none", padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
              background: bg, color: tone,
            }}
          >
            {VERDICT_LABEL[d.verdict]}
          </span>
        ) : null}
      </div>
      <span className="t-meta" style={{ color: "var(--dim)" }}>
        {d.geo === null ? "raw IP · no location" : d.geo.country}
        {" · "}
        {d.program ? d.program.split("/").pop() : "unattributed"}
        {" · "}
        {d.connections} connection{d.connections === 1 ? "" : "s"}
      </span>
    </button>
  );
}
