# Motion and States

Every data-driven view must design all of these states. Build agents list
each state in their spec's Behavior section.

## 1. Standard states

| State | Visual | Text pattern |
|-------|--------|-------------|
| Loading | skeleton rows in `--ln-soft`, no spinner longer than 300 ms without skeleton | — |
| Empty | `EmptyState` | "Nothing here yet — <why>. <how to fill>." |
| Live | `--anim-pulse` dot in `--hot` + "LIVE" label | — |
| Paused (capture) | `--warn` pill "PAUSED" + banner | "CAPTURE PAUSED — nothing is being recorded · resume from the indicator above" |
| Disconnected (Agent) | `--dim` overlay on data + banner | "Lost connection to <agent>. Reconnecting…" |
| Error | inline `--hot` text + retry | "<What failed> — <why>. <next step>." |
| Redacted | `RedactedValue` | "REDACTED BEFORE WRITE" |
| Permission denied | lock icon + reason | "Not allowed by profile <name>." |
| Kill Switch active | persistent `--hot` bar on every screen | "Kill Switch on — internet is cut except the allowlist. [Turn off]" |
| Cloud AI in use | `--warn` "CLOUD" badge on the AI message | — |
| Outbound feature on (rebuild) | `--warn` `OutboundBadge` in the status bar | "DEEP INSPECTION ON · 2 apps" · "ROUTE PROBES ON" · "CLOUD SOURCES ON" |
| Cached view (rebuild) | `CachedLabel` + `--dim` timestamp | "cached · as of 14:02" |
| Agent integrity at risk (rebuild) | `AgentHealthStrip` in `--hot`, not dismissible | "Agent integrity at risk — <reason>" |
| First-time destination (rebuild) | dot fade-in + `--anim-flow` arc; repeat destinations get a static "seen before" tick | — |
| No AI model | `EmptyState` | "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI." |

## 2. Motion rules

1. Motion shows *liveness and flow*, never decoration.
2. Infinite animations only for: live indicators, active edges, cursor,
   anomaly flag.
3. Respect `ui.motion` and OS reduce-motion.
4. No animation delays interaction; transitions ≤ 200 ms.
5. New events in streams slide in at most 1 per `ui.event_rate_sec`
   visually (prototype ticker); the full stream is available in the table
   without throttling.

## 3. Action-state visuals (PlanView)

| Step state | Visual |
|-----------|--------|
| pending | `--dim` number |
| awaiting_confirm | `--hot` outline + `DESTRUCTIVE` tag if destructive + confirm button |
| running | `--anim-pulse` |
| succeeded | `--ok` "✓ RAN" |
| failed | `--hot` "FAILED" + retry/skip/cancel |
| denied | struck through + reason |
