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
