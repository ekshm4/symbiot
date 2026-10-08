// The CONNECTIONS health screen — connection-health behaviours 1, 3, 4 and 5.
//
// It owns the keepalive loop and turns its state into the three things a user
// needs: which machines are up, how far away each one is, and a toast when one
// comes or goes. The pure parts (the state machine, the p50, the backoff) are
// in `keepalive.ts` and `backoff.ts`; what is left here is wiring and wording.

import { useCallback, useRef, useState } from "react";
import { EmptyState, Pill, type Tone } from "../../../ui/components";
import { Panel, Toast } from "../../../ui/primitives";
import type { AgentHealth, LinkState, Machine } from "../types";
import { rttP50, useKeepalive } from "./keepalive";
import { StaleOverlay } from "./StaleOverlay";

const STATE_TONE: Record<LinkState, Tone> = {
  online: "ok",
  reconnecting: "warn",
  offline: "hot",
};

/**
 * Behaviour 5: "A toast announces offline/online transitions". OFFLINE and
 * ONLINE — the intermediate `reconnecting` is not announced, so one dropped
 * packet does not produce a notice, and a machine that is simply switched off
 * produces exactly one.
 *
 * Coming online is announced only when the machine had been offline. Every
 * connection starts in `reconnecting` and its first successful ping is
 * therefore a reconnecting→online transition: announcing those would greet the
 * user with a toast per machine at every launch, which is how an App teaches
 * someone to ignore its notices.
 */
export function announceTransition(to: LinkState, from: LinkState): boolean {
  if (to === "offline") return true;
  return to === "online" && from === "offline";
}

/** Behaviour 5's wording. One function so the toast and nothing else decides. */
export function transitionSentence(machineName: string, to: LinkState): string {
  return to === "online"
    ? `${machineName} is back online.`
    : `Lost connection to ${machineName}. Reconnecting…`;
}

interface ShownToast {
  /** Unique per transition, so two of the same transition cannot collapse. */
  key: string;
  machineName: string;
  to: LinkState;
}

export interface ConnectionHealthViewProps {
  machines: readonly Machine[];
  /** One `system.ping`; see `KeepaliveOptions.ping`. */
  ping: (agentId: string) => Promise<number | null>;
  nowMs: number;
  /**
   * Which machine is this one. Behaviour 5 announces transitions "for remote
   * Agents": a toast saying the laptop you are typing on went offline is
   * noise, since the App would not be running to show it.
   */
  localMachineId?: string | null;
  now?: () => number;
  intervalMs?: number;
  rand?: () => number;
}

export function ConnectionHealthView({
  machines, ping, nowMs, localMachineId = null, now, intervalMs, rand,
}: ConnectionHealthViewProps) {
  const [toasts, setToasts] = useState<readonly ShownToast[]>([]);
  // Only used to make each toast key unique; it is never rendered, so it does
  // not need to be state.
  const seq = useRef(0);

  // `machines` identity changes on every parent render; the names do not. The
  // callback is what the keepalive hook holds in a ref, so capturing the array
  // here is safe, but the id list it keys its timers on must stay stable.
  const nameOf = useCallback(
    (id: string) => machines.find((m) => m.id === id)?.name ?? id,
    [machines],
  );

  const onTransition = useCallback(
    (agentId: string, to: LinkState, from: LinkState) => {
      // The hook already fires this only on a real change; the guard is
      // repeated because "once per transition" is the behaviour and a toast
      // per failed ping would mean four notices a minute for a machine that
      // is simply switched off.
      if (to === from) return;
      // Behaviour 5: "for remote Agents". A toast saying the laptop you are
      // typing on went offline is noise — the App would not be running to
      // show it.
      if (agentId === localMachineId) return;
      if (!announceTransition(to, from)) return;
      seq.current += 1;
      setToasts((prev) => [
        ...prev,
        { key: `${agentId}-${to}-${seq.current}`, machineName: nameOf(agentId), to },
      ]);
    },
    [localMachineId, nameOf],
  );

  const health = useKeepalive({
    agentIds: machines.map((m) => m.id),
    ping,
    now,
    intervalMs,
    rand,
    onTransition,
  });

  if (machines.length === 0) {
    return (
      <Panel title="CONNECTIONS">
        <EmptyState title="No machines paired yet" />
      </Panel>
    );
  }

  return (
    <Panel title="CONNECTIONS">
      <div data-testid="toasts" style={{ display: "grid", gap: "var(--sp-2)" }}>
        {toasts.map((t) => (
          <Toast
            key={t.key}
            kind={t.to === "online" ? "ok" : "error"}
            onDismiss={() => setToasts((prev) => prev.filter((x) => x.key !== t.key))}
          >
            {transitionSentence(t.machineName, t.to)}
          </Toast>
        ))}
      </div>

      <ul style={{ listStyle: "none", margin: "var(--sp-3) 0 0", padding: 0,
                   display: "grid", gap: "var(--sp-3)" }}>
        {machines.map((m) => {
          const h: AgentHealth | undefined = health.get(m.id);
          const state = h?.state ?? "reconnecting";
          const p50 = h ? rttP50(h.samples, nowMs) : null;
          return (
            <li key={m.id} data-testid={`health-${m.id}`} data-state={state}>
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}>
                <Pill tone={STATE_TONE[state]} label={`${m.name} is ${state}`}
                      pulsing={state === "online"}>
                  {state.toUpperCase()}
                </Pill>
                <span className="t-body" style={{ color: "var(--ink)" }}>{m.name}</span>
                {/* Behaviour 4. "—" when the one-minute window holds no sample:
                    a number here would be a measurement nobody took. */}
                <span className="t-meta" data-testid={`rtt-${m.id}`}
                      style={{ color: "var(--mut)" }}>
                  {p50 === null ? "latency —" : `latency p50 ${p50} ms`}
                </span>
              </div>
              <StaleOverlay
                state={state}
                machineName={m.name}
                lastUpdateMs={h?.lastUpdateMs ?? null}
                nowMs={nowMs}
              >
                <p className="t-meta" data-testid={`detail-${m.id}`}
                   style={{ margin: 0, color: "var(--mut)" }}>
                  {m.role} · {m.state}
                </p>
              </StaleOverlay>
            </li>
          );
        })}
      </ul>
    </Panel>
  );
}
