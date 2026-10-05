import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { FakeAgentClient } from "./testkit/fakeAgent";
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

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App agent={agent} />
  </StrictMode>,
);
