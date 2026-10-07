// Test-only Agent fakes for this section.
//
// `app/src/testkit`'s `FakeAgentClient` deliberately THROWS for
// `subscribe("alerts", …)` — "never fake a capability", and alert replay was
// not in increment 0. This section's specs do need live alerts, so the
// subscription is driven by hand here, the same way
// `event-stream/EventStreamView.test.tsx` drives the event one.
//
// It extends the real fake rather than inventing a client, so every method a
// test does NOT drive still behaves as the contract says.

import { act } from "@testing-library/react";
import { FakeAgentClient } from "../../testkit/fakeAgent";
import type { AgentClient, ToolResult } from "../../contracts/types";
import type { Alert } from "./types";

export interface ControllableAgent extends AgentClient {
  /** Deliver a batch, as `alerts.push` would (tool-api.md §4). */
  pushAlerts(batch: readonly Alert[], dropped?: number): void;
  /** Every `call()` this client received, for asserting tool use. */
  readonly calls: { tool: string; args: object }[];
}

export interface ControllableAgentOptions {
  /** Canned `tools.call` results, by tool name. */
  results?: Record<string, ToolResult<unknown>>;
}

export function controllableAgent(opts: ControllableAgentOptions = {}): ControllableAgent {
  const client = new FakeAgentClient("test-agent", { hostname: "ek-laptop" });
  const calls: { tool: string; args: object }[] = [];
  let sink: ((items: unknown[], dropped: number) => void) | null = null;

  const agent = client as unknown as ControllableAgent;

  (agent as { subscribe: AgentClient["subscribe"] }).subscribe = (kind, _where, onBatch) => {
    if (kind !== "alerts") {
      throw new Error(`controllableAgent drives "alerts", not "${kind}"`);
    }
    sink = onBatch;
    return () => {
      sink = null;
    };
  };

  (agent as { call: AgentClient["call"] }).call = async (tool, args) => {
    calls.push({ tool, args });
    const canned = opts.results?.[tool];
    if (canned !== undefined) return canned as ToolResult<never>;
    // No canned result means the test did not expect this tool. Resolving
    // `ok: true` with an empty output is what teaches a screen to depend on a
    // call that was never wired up.
    return {
      ok: false,
      error: { code: "NOT_FOUND", message: `no canned result for ${tool}`, retryable: false },
    };
  };

  Object.defineProperty(agent, "calls", { get: () => calls });
  agent.pushAlerts = (batch, dropped = 0) => {
    act(() => {
      sink?.([...batch], dropped);
    });
  };

  return agent;
}
