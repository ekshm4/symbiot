// The window's entry point.
//
// The UI is `src/design/` — the design's own React app, moved in rather than
// reinterpreted. This file is the seam: it mounts that App and hands it the
// live Agent, so the screens are the design's and the data is this machine's.

import { createRoot } from "react-dom/client";
import App from "./design/App";
import "./design/styles/design-system/styles.css";
import "./design/styles/app.css";
import "./design/styles/accessibility.css";
import "./design/styles/sidebar.css";

createRoot(document.getElementById("root")!).render(<App />);
