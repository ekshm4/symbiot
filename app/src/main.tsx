import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { createTauriWindowApi, isTauri } from "./tauri/windowApi";
import { FakeAgentClient } from "./testkit/fakeAgent";
import { BridgeAgentClient } from "./dev/bridgeAgent";
import { createActionsAgent } from "./features/actions/socketAgent";
import { queryAlerts } from "./features/user-layer";
import "./ui/tokens.css";
import "./app.css";

// Dev shell: the testkit fake with a slice of synthetic traffic, so the App
// renders with no Agent present. The real client arrives in step 2.
const agent = new FakeAgentClient("dev", {
  hostname: "dev-host",
  events: Array.from({ length: 40 }, (_, i) => ({
    schema: { version: "1.0" },
    "@timestamp": new Date(Date.now() - (40 - i) * 1500).toISOString().replace("Z", "000Z"),
    event: {
      id: `dev-${i}`, ingested: new Date().toISOString(), kind: "event" as const,
      category: (i % 3 === 0 ? "network" : "process") as "network" | "process",
      type: "start", action: "exec", outcome: "success" as const,
      module: "capture.process", sequence: i + 1,
    },
    agent: { id: "dev", version: "0.1.0" },
    host: { hostname: "dev-host" },
    symbiot: { redactions: [] },
    process: { pid: 1000 + i, name: ["git", "chrome", "apt-get"][i % 3], args: [] },
    ...(i % 3 === 0
      ? { destination: { ip: "140.82.121.4", port: 443 },
          network: { transport: "tcp", direction: "outbound", bytes: 2048 } }
      : {}),
  })),
  offsets: Array.from({ length: 40 }, (_, i) => i * 1500),
  speed: 1,
  batchSize: 1,
});

// With VITE_SYMBIOT_BRIDGE set, the screens run against the REAL Agent through
// tools/dev/bridge.mjs. Without it, the testkit fake, so `npm run dev` works
// with nothing else running.
const bridge = import.meta.env.VITE_SYMBIOT_BRIDGE as string | undefined;
const bridgeClient = bridge ? new BridgeAgentClient(bridge) : null;
const client = bridgeClient ?? agent;

// The confirm flow, over the bridge's `/rpc`. Only with a bridge: the fake
// serves no `actions.*`, and an adapter over it would be a confirm dialog
// confirming nothing.
//
// The bridge declares `operator:dev-bridge`, so a plan can be PROPOSED here
// and the confirmation itself is refused by the Agent (DENIED_BY_ACTOR).
// That is the correct behaviour and the reason this is usable for checking
// the flow without being a way around consent.
const actions = bridgeClient
  ? createActionsAgent(bridgeClient.rpc, {
      id: bridgeClient.id,
      hostname: bridgeClient.info.hostname,
      role: bridgeClient.info.role,
    })
  : null;

// The alerts the Agent's rules raised. Only with a bridge, for the same
// reason as `actions`: the fake serves no `alerts.query`, and polling it
// would fill the inbox with nothing while reporting success.
const pollAlerts = bridgeClient
  ? () => queryAlerts(bridgeClient.rpc)
  : undefined;

if (bridge) {
  // eslint-disable-next-line no-console
  console.info(
    `[symbiot] using the dev bridge at ${bridge}: reads are live, a plan can ` +
      `be proposed, and confirming is refused because the bridge is an ` +
      `operator and not a human`,
  );
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App
      agent={client}
      actions={actions}
      pollAlerts={pollAlerts}
      // The real window only exists inside the Tauri webview. In a browser
      // this stays undefined and App falls back to createFakeWindowApi, so
      // the title bar renders and its buttons visibly do nothing — which is
      // the honest outcome for a browser tab, rather than throwing on click.
      windowApi={isTauri() ? createTauriWindowApi() : undefined}
    />
  </StrictMode>,
);
