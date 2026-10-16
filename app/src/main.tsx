// The window's entry point.
//
// The UI is `src/design/` — the design's own React app, moved in rather than
// reinterpreted. This file is the seam: it connects to `symbiotd`, fills the
// tables that app reads, and mounts it. The screens are the design's; the data
// is this machine's.
//
// With no Agent the tables stay EMPTY and the app renders its offline state.
// It never falls back to the design's fixtures: demo traffic drawn as this
// machine's own traffic is the one failure a security cockpit cannot have.

import { createRoot } from "react-dom/client";
import App from "./design/App";
import { startLive } from "./live/connect";
import "./design/styles/design-system/styles.css";
import "./design/styles/app.css";
import "./design/styles/accessibility.css";
import "./design/styles/sidebar.css";

async function start() {
  const live = await startLive();
  if (!live) {
    // eslint-disable-next-line no-console
    console.info(
      "[symbiot] no Agent: start symbiotd, or run with VITE_SYMBIOT_BRIDGE. "
        + "Every screen shows its empty state until one answers.",
    );
  }
  createRoot(document.getElementById("root")!).render(
    <App demoState={live ? "live" : "offline"} />,
  );
}

void start();
