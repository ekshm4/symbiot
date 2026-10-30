// Home — the screen the window opens on.
//
// It answers "is this machine all right" before anything asks the user to go
// looking, then offers the two or three places worth going. The design puts a
// headline, a sub-line and a grid of stat cards; each card is a number, what
// it is, and one line of context.
//
// Every card links to the screen that can prove its number. A figure with no
// way to check it is a figure people either over-trust or ignore, and both
// are worse than a number you can click.

import type { ReactNode } from "react";
import { Icon } from "../../ui/icons";
import type { HomeData } from "./useHomeData";

export interface HomeViewProps {
  data: HomeData;
  onOpen: (viewId: string) => void;
}

export function HomeView({ data, onOpen }: HomeViewProps) {
  const tone = data.headline.tone;
  const headlineColor =
    tone === "hot" ? "var(--hot)" : tone === "warn" ? "var(--warn)" : "var(--ink)";

  return (
    <section
      data-testid="home"
      style={{ padding: "var(--sp-6)", display: "grid", gap: "var(--sp-5)", maxWidth: "72rem" }}
    >
      <header style={{ display: "grid", gap: "var(--sp-2)" }}>
        <h1
          className="t-hero"
          data-testid="home-headline"
          style={{
            margin: 0,
            display: "flex",
            alignItems: "center",
            gap: "var(--sp-3)",
            color: headlineColor,
          }}
        >
          <span style={{ color: tone === "ok" ? "var(--brand)" : headlineColor, display: "flex" }}>
            {tone === "ok" ? <Icon name="ShieldCheck" size={24} /> : <Icon name="OctagonAlert" size={24} />}
          </span>
          {data.headline.text}
        </h1>
        <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
          {data.connected
            ? data.capture === "capturing"
              ? "Recording what this machine does. Nothing leaves it."
              : "An Agent is connected, but nothing is being recorded right now."
            : "Start `symbiotd` and the screens below fill in. Until then there is nothing to show."}
        </p>
      </header>

      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(16rem, 1fr))",
          gap: "var(--sp-4)",
        }}
      >
        <StatCard
          label="Need you"
          value={data.needYou}
          icon={<Icon name="OctagonAlert" size={16} />}
          tone={data.actNow > 0 ? "hot" : data.needYou > 0 ? "warn" : "ok"}
          onOpen={() => onOpen("alerts")}
          openLabel="Open alerts"
          footer={
            data.needYou === 0
              ? "nothing open"
              : `${data.actNow} act now · ${data.watch} to watch`
          }
        />

        <StatCard
          label="Places this machine talks to"
          value={data.destinations}
          icon={<Icon name="Globe" size={16} />}
          tone={data.flagged > 0 ? "warn" : "ok"}
          onOpen={() => onOpen("globe")}
          openLabel="Open the globe"
          footer={
            data.destinations === null
              ? "no Agent connected"
              : data.flagged > 0
                ? `${data.flagged} marked worth a look`
                : "all marked fine"
          }
        />

        <StatCard
          label="Programs using the network"
          value={data.programs}
          icon={<Icon name="Activity" size={16} />}
          tone="ok"
          onOpen={() => onOpen("services")}
          openLabel="Open the services tree"
          footer={
            data.programs === null
              ? "no Agent connected"
              : data.programs === 0
                ? "nothing seen yet"
                : "seen since this Agent started"
          }
        />

        <StatCard
          label="Sent off this machine"
          value={0}
          icon={<Icon name="Lock" size={16} />}
          tone="ok"
          footer="127.0.0.1 only · no cloud model configured"
        />
      </div>

      {/* The design's lower half: who is talking, where to, and a figure per
          screen that can prove itself. All derived from data already on
          screen elsewhere — nothing here is a second fetch. */}
      {data.topPrograms.length > 0 || data.topCountries.length > 0 ? (
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "repeat(auto-fit, minmax(20rem, 1fr))",
            gap: "var(--sp-4)",
          }}
        >
          <Panel title="Programs using the network" testId="top-programs"
                 onOpen={() => onOpen("services")} openLabel="Open the services tree">
            {data.topPrograms.length === 0 ? (
              <p className="t-body" style={{ margin: 0, color: "var(--dim)" }}>
                Nothing has opened a connection yet.
              </p>
            ) : (
              <ol style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
                {data.topPrograms.map((p, i) => (
                  <li key={`${p.program}-${p.pid}`}
                      data-testid={`program-${p.program}`}
                      style={{ display: "flex", alignItems: "baseline", gap: "var(--sp-3)" }}>
                    <span className="t-meta" style={{ color: "var(--dim)", width: "1rem" }}>{i + 1}</span>
                    <span className="t-body" style={{ color: "var(--ink)", flex: 1, minWidth: 0 }}>
                      {p.program}
                      <span className="t-meta" style={{ color: "var(--dim)" }}>
                        {p.pid === null ? "" : ` · pid ${p.pid}`}
                      </span>
                    </span>
                    <span
                      className="t-meta"
                      style={{
                        color: p.flagged > 0 ? "var(--warn)" : "var(--mut)",
                        fontVariantNumeric: "tabular-nums",
                      }}
                    >
                      {p.connections}
                    </span>
                  </li>
                ))}
              </ol>
            )}
          </Panel>

          <Panel title="Where it talks to" testId="top-countries"
                 onOpen={() => onOpen("globe")} openLabel="Open the globe">
            {data.topCountries.length === 0 ? (
              <p className="t-body" style={{ margin: 0, color: "var(--dim)" }}>
                {data.unplaced > 0
                  ? "No destination could be placed: there is no GeoIP database on this machine."
                  : "Nothing has left this machine yet."}
              </p>
            ) : (
              <ol style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
                {data.topCountries.map((c) => (
                  <li key={c.code} data-testid={`country-${c.code}`}
                      style={{ display: "flex", alignItems: "baseline", gap: "var(--sp-3)" }}>
                    <span className="t-body" style={{ color: "var(--ink)", flex: 1 }}>{c.name}</span>
                    <span className="t-meta"
                          style={{ color: "var(--mut)", fontVariantNumeric: "tabular-nums" }}>
                      {c.connections}
                    </span>
                  </li>
                ))}
              </ol>
            )}
            {data.unplaced > 0 && data.topCountries.length > 0 ? (
              <p className="t-meta" data-testid="home-unplaced"
                 style={{ margin: "var(--sp-2) 0 0", color: "var(--dim)" }}>
                {data.unplaced} more could not be placed: no GeoIP database.
              </p>
            ) : null}
          </Panel>
        </div>
      ) : null}

      <div
        data-testid="home-health"
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(auto-fit, minmax(13rem, 1fr))",
          gap: "var(--sp-3)",
        }}
      >
        {data.health.map((h) => (
          <button
            key={h.id}
            type="button"
            className="card press"
            data-testid={`health-${h.id}`}
            aria-label={`Open ${h.label}`}
            onClick={() => onOpen(h.viewId)}
            style={{
              display: "grid", gap: 2, textAlign: "left", border: "none",
              font: "inherit", cursor: "pointer", padding: "var(--sp-3)",
            }}
          >
            <span className="t-meta" style={{ color: "var(--dim)" }}>{h.label}</span>
            <strong className="t-h2" style={{ color: "var(--ink)" }}>{h.value}</strong>
            <span className="t-meta" style={{ color: "var(--mut)" }}>{h.note}</span>
          </button>
        ))}
      </div>
    </section>
  );
}

function Panel({
  title, testId, children, onOpen, openLabel,
}: {
  title: string;
  testId: string;
  children: ReactNode;
  onOpen: () => void;
  openLabel: string;
}) {
  return (
    <section className="card" data-testid={testId}
             style={{ display: "grid", gap: "var(--sp-3)", alignContent: "start" }}>
      <div style={{ display: "flex", alignItems: "baseline", justifyContent: "space-between", gap: "var(--sp-2)" }}>
        <h2 className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{title}</h2>
        <button
          type="button"
          className="t-meta press"
          onClick={onOpen}
          aria-label={openLabel}
          style={{
            border: "none", background: "transparent", color: "var(--brand)",
            cursor: "pointer", padding: 0, font: "inherit",
          }}
        >
          See all
        </button>
      </div>
      {children}
    </section>
  );
}

function StatCard({
  label, value, icon, tone, footer, onOpen, openLabel,
}: {
  label: string;
  /** `null` renders an em dash: the Agent did not say, which is not zero. */
  value: number | null;
  icon: ReactNode;
  tone: "ok" | "warn" | "hot";
  footer: string;
  onOpen?: () => void;
  openLabel?: string;
}) {
  const color =
    tone === "hot" ? "var(--hot)" : tone === "warn" ? "var(--warn)" : "var(--ink)";

  const body = (
    <>
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: "var(--sp-2)",
        }}
      >
        <span className="t-body" style={{ color: "var(--mut)" }}>{label}</span>
        <span style={{ color: "var(--dim)", display: "flex" }}>{icon}</span>
      </div>
      <strong className="t-stat" style={{ color, fontWeight: 600 }}>
        {/* An em dash, not "0": "0 destinations" on a machine plainly using
            the network is a claim, and this one cannot be made without an
            Agent. */}
        {value === null ? "—" : value.toLocaleString()}
      </strong>
      <span className="t-meta" style={{ color: "var(--dim)" }}>{footer}</span>
    </>
  );

  const style: React.CSSProperties = {
    display: "grid",
    gap: "var(--sp-2)",
    textAlign: "left",
    width: "100%",
    border: "none",
    font: "inherit",
  };

  if (!onOpen) {
    return <div className="card" style={style}>{body}</div>;
  }
  return (
    <button
      type="button"
      className="card press"
      onClick={onOpen}
      // The name says where it goes, not what it shows: a card announced as
      // "Need you, 4" gives a screen reader user a number and no way out.
      aria-label={openLabel}
      style={{ ...style, cursor: "pointer" }}
    >
      {body}
    </button>
  );
}
