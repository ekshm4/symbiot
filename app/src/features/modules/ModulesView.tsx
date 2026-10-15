// The Modules screen.
//
// Three sections, in the order someone asks about them: what is capturing,
// what is switched on, and what the design has that this build does not.
//
// Nothing here is a control. No tool changes any of these, so the screen says
// where they ARE changed rather than offering a switch that would silently do
// nothing — a dead toggle on a security screen is worse than no toggle.

import { Page, PageHeader } from "../../ui/page";
import { Icon } from "../../ui/icons";
import { moduleRows, NOT_IN_THIS_BUILD, surprising, switchesOf } from "./modules";
import type { AgentStatus } from "../../contracts/types";

export interface ModulesViewProps {
  status: AgentStatus | null;
}

const HEALTH_TONE: Record<string, string> = {
  ok: "var(--ok)",
  degraded: "var(--warn)",
  failed: "var(--hot)",
  disabled: "var(--dim)",
};

export function ModulesView({ status }: ModulesViewProps) {
  const modules = moduleRows(status);
  const switches = switchesOf(status);

  return (
    <Page testId="modules-view">
      <PageHeader
        title="Modules"
        description="What is watching this machine, and what is switched on."
      />

      <h2 className="t-label" style={{ margin: "0 0 var(--sp-2)", color: "var(--dim)" }}>
        CAPTURE
      </h2>
      {modules.length === 0 ? (
        <p className="t-body" data-testid="no-modules" style={{ color: "var(--mut)" }}>
          {/* Two different facts, and a blank list reads as the harmless one. */}
          {status
            ? "The Agent reports no capture modules. Nothing is being recorded."
            : "No Agent is connected, so nothing here can be read."}
        </p>
      ) : (
        <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
          {modules.map((m) => (
            <li
              key={m.id}
              className="card"
              data-testid={`module-${m.id}`}
              style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <span
                  aria-hidden="true"
                  style={{
                    width: 8, height: 8, borderRadius: "var(--r-round)", flex: "none",
                    background: HEALTH_TONE[m.health] ?? "var(--dim)",
                  }}
                />
                <strong className="t-body" style={{ color: "var(--ink)" }}>{m.label}</strong>
                <span
                  className="t-meta"
                  style={{
                    padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                    background: m.health === "ok" ? "var(--ok-bg)" : "var(--warn-bg)",
                    color: HEALTH_TONE[m.health] ?? "var(--mut)",
                  }}
                >
                  {m.health === "ok" ? "running" : m.health}
                </span>
                <code className="t-code" style={{ color: "var(--dim)" }}>{m.id}</code>
              </div>
              {m.what ? (
                <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{m.what}</p>
              ) : null}
              {/* The Agent's own note — this is where "eBPF unavailable, using
                  the /proc poller" reaches the user, which is the single most
                  important sentence about what it can see. */}
              {m.note ? (
                <p className="t-meta" data-testid={`module-note-${m.id}`}
                   style={{ margin: 0, color: "var(--mut)" }}>
                  {m.note}
                </p>
              ) : null}
              {m.last_error ? (
                <p className="t-meta" style={{ margin: 0, color: "var(--hot)" }}>{m.last_error}</p>
              ) : null}
            </li>
          ))}
        </ul>
      )}

      <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
        SWITCHES
      </h2>
      <ul
        data-testid="switches"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
      >
        {switches.map((s) => (
          <li
            key={s.id}
            className="card"
            data-testid={`switch-${s.id}`}
            style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}>
              <strong className="t-body" style={{ color: "var(--ink)" }}>{s.label}</strong>
              <span
                className="t-meta"
                data-testid={`switch-state-${s.id}`}
                style={{
                  padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                  background: surprising(s) ? "var(--warn-bg)" : "var(--neutral-bg)",
                  color: surprising(s) ? "var(--warn)" : "var(--mut)",
                }}
              >
                {s.state === "on" ? "ON" : "OFF"}
              </span>
            </div>
            <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{s.meaning}</p>
          </li>
        ))}
      </ul>
      {switches.length > 0 ? (
        <p className="t-meta" style={{ margin: "var(--sp-2) 0 0", color: "var(--dim)" }}>
          These are read here and changed in the Agent's own config. No button
          on this screen can turn one on.
        </p>
      ) : null}

      <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
        NOT IN THIS BUILD
      </h2>
      <ul
        data-testid="absent-modules"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-1)" }}
      >
        {NOT_IN_THIS_BUILD.map(([name, needs]) => (
          <li
            key={name}
            className="t-body"
            style={{ display: "flex", gap: "var(--sp-2)", color: "var(--dim)", alignItems: "baseline" }}
          >
            <Icon name="Minus" size={13} />
            <span><strong style={{ color: "var(--mut)" }}>{name}</strong> — needs {needs}.</span>
          </li>
        ))}
      </ul>
    </Page>
  );
}
