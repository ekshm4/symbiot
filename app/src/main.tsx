import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { createTauriWindowApi, isTauri } from "./tauri/windowApi";
import { FakeAgentClient } from "./testkit/fakeAgent";
import { BridgeAgentClient } from "./dev/bridgeAgent";
import { createActionsAgent } from "./features/actions/socketAgent";
import { queryAlerts } from "./features/user-layer";
import { setAlertStatus } from "./features/user-layer/alerts/live";
import {
  DEMO_AUDIT, DEMO_DESTINATIONS, DEMO_MACHINE, DEMO_ROLLUPS, DEMO_RULES,
  DEMO_PLANS, DEMO_STATUS, DEMO_TREE, demoAlerts,
} from "./testkit/demo";
// The design's two faces, as FILES in the bundle — not a Google Fonts link.
// P1: the window must render identically with no network, and a webfont
// fetched at runtime is both a request leaving the machine and a fallback
// nobody tested. Latin only, and only the weights the stylesheet asks for.
import "@fontsource/space-grotesk/latin-400.css";
import "@fontsource/space-grotesk/latin-500.css";
import "@fontsource/space-grotesk/latin-600.css";
import "@fontsource/space-grotesk/latin-700.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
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
  // So Core draws its per-source counts in the no-Agent run. With a bridge
  // these come from the real `system.status` and this is never read.
  status: { ...DEMO_STATUS },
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
  // The demo inbox, so the alerts screen and Home's counts have something to
  // show. Three findings, matching the three rules that actually ship.
  : demoAlerts;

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
      // Review & label writes through the same bridge. Without one there is
      // nothing to record a decision, and the queue says so instead of
      // offering buttons that would go nowhere.
      setAlertStatus={
        bridgeClient
          ? async (alert, action) => {
              await setAlertStatus(bridgeClient.rpc, alert.alert.id, action);
            }
          : undefined
      }
      // Without a bridge there is no Agent, so the screens stand on demo
      // data — labelled as such in the machine pill, with the status bar
      // still reading OFFLINE. Every address in it is a documentation range
      // (RFC 5737 / RFC 3849) that routes nowhere, so nothing here can be
      // mistaken for this machine's own traffic.
      machineName={bridgeClient ? undefined : DEMO_MACHINE}
      demoAudit={
        bridgeClient
          ? undefined
          : { records: DEMO_AUDIT, chain: { ok: true, checked: DEMO_AUDIT.length } }
      }
      demoRules={bridgeClient ? undefined : DEMO_RULES}
      demoPlans={bridgeClient ? undefined : DEMO_PLANS}
      demoVisual={
        bridgeClient
          ? undefined
          : {
              destinations: DEMO_DESTINATIONS,
              rollups: DEMO_ROLLUPS,
              tree: DEMO_TREE,
              geo: { databasePresent: false, home: null },
            }
      }
      // The real window only exists inside the Tauri webview. In a browser
      // this stays undefined and App falls back to createFakeWindowApi, so
      // the title bar renders and its buttons visibly do nothing — which is
      // the honest outcome for a browser tab, rather than throwing on click.
      windowApi={isTauri() ? createTauriWindowApi() : undefined}
    />
  </StrictMode>,
);
