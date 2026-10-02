# Claude Design — refine Symbiot Desktop to a professional look (made v2)

**Serves:** design: refining the existing Symbiot Desktop design, inside the Claude Design project that created it
**Inputs:** the existing Symbiot Desktop design in its Claude Design project; reference images 1–8 (in the order below); tokens from `00-foundation/design/design-tokens.md`
**Outputs:** refined screens in two passes, plus a short change list (including any proposed token changes)
**Gate:** Ek reviews each pass; token changes go to `00-foundation/design/` only after approval

## How to use it

1. Open the **existing Symbiot Desktop project in Claude Design** (the one
   that designed it). Work in that project rather than a new one, so Claude
   Design refines its own screens and keeps their history. Upload only the
   **8 reference images, in this order**:
   1. finance dashboard (light, with the notification panel)
   2. invoice table (light, with the insights rail)
   3. dark biotech visualization
   4. support ticket with AI summary
   5. CRM team cards with bar charts
   6. dark VPN map
   7. dark medical 3D dashboard
   8. drone missions map
2. Paste everything inside the box below.
3. Run **Pass 1** first, review it, then ask for **Pass 2**.

---

```
Refine the Symbiot Desktop design you made in this project into a
professional, production-grade desktop app design. Work on your existing
screens and keep every feature, screen, data value and piece of copy. This is
a visual and structural refinement of your own design, not a redesign of what
the product does.

WHAT SYMBIOT IS
A local-first Linux security cockpit. A light agent on each machine watches what
every program does; the app shows it, explains anything unusual in one plain
sentence, and lets the user act safely: PLAN → CONFIRM → EXECUTE, never automatic.
Primary user: a developer who looks after a laptop and a server or two and is not
a security specialist. Tagline: "See everything. Share nothing." It must feel like a
serious, calm, trustworthy engineering tool, not a hacker toy and not a
consumer app.

WHAT IS WRONG WITH THE CURRENT VERSION (fix these)
- Type is too small and too uniform: almost everything is 9–11px uppercase
  monospace, so nothing stands out and long reading is tiring.
- Weak hierarchy: every card has the same weight; the Home page shows 16
  same-sized cards, so the "2 things need you now" message gets lost.
- Low contrast: secondary text and borders are too faint on the dark background.
- Navigation is a thin row of top tabs plus sub-tabs; sections are hard to find.
- Some pages are mostly empty space (Plan view), and others are cramped (Core, Home).
- The status bar is crowded with tiny indicators.

USE THE REFERENCE IMAGES FOR QUALITY, NOT FOR COPYING
Take the craft (spacing, hierarchy, card treatment, tables, charts, side panels),
never the brands, logos, names, illustrations or exact layouts. What to take from each:
- Ref 1 (finance dashboard): page header with a one-line status and "updated at"
  time; KPI cards with a large number, a delta chip and a small label; a smooth line
  and area chart with a segmented control; a right-hand notification panel with
  Inbox / Important tabs, a priority and module filter popover, and action cards
  that each carry one clear button.
- Ref 2 (invoice table): a clean data table (tabs with counts, status chips with an
  icon and text, a sortable header, mono only for IDs and amounts, generous row
  height); a right "insights" rail with severity-tinted action cards (high = pink
  tint, medium = amber tint) and a summary-bucket row above or below the table.
- Ref 3 (dark biotech): dark data visualization done well. Left sidebar with
  grouped navigation and an active-item accent, a large canvas, a right "Selected
  item" panel with chips, progress rings, and a primary (accent) plus secondary button pair.
- Ref 4 (support ticket): the AI pattern. A "summary" card of key: value technical
  facts, an AI-written answer card with "Thought for 2s", a "Was this helpful?"
  thumbs control, and a composer with a clear primary action ("Accept & Send"). Use
  this for Explain and for proposing a plan.
- Ref 5 (CRM cards): stat cards with a "…" menu; a bar chart with an average
  reference line and a hover tooltip; a segmented progress bar ("6/12"); an
  "Other info" key: value footer.
- Ref 6 (VPN map, dark): the closest match to our Globe. Left list of locations with
  flags and actions, a dotted world map with a home pin and connection lines,
  floating location callouts, and a right connection-detail panel.
- Ref 7 (medical 3D, dark): glassy dark panels, metric tiles with a value, unit,
  range and sparkline, and callout labels attached to points on a visualization.
- Ref 8 (drone map): a route drawn on a map with hazard zones marked by red
  hatching and warning icons; a list of items with progress and status
  ("Deviation", "Re-routing"); a floating detail card on the map; small instrument
  tiles along the bottom.

DESIGN SYSTEM (keep the Symbiot identity, raise the craft)
Colors: keep the tokens exactly. Dark is the default theme: background #0C0B0E,
panels #15141A, text #EDEAE3, accent / ACT NOW #F5256F, OK / local-only #17A398,
WATCH / anything leaving the machine #D98E2B. You may add at most two extra
surface steps (for example a raised panel and a hover row) and raise secondary
text and border opacity until all text meets WCAG AA (4.5:1). List any change
under "Proposed token changes". Also deliver a light theme (background #F2EDE4,
panels #FFFFFF, text #17130E, same accents) at the same quality as refs 1, 2, 5 and 8.
Type:
- Space Grotesk for all UI text, in sentence case. Base 14px; secondary 13px; small
  labels 12px.
- Page titles 22px/600, card titles 15px/600, KPI numbers 28–32px with tabular
  figures.
- IBM Plex Mono ONLY for data: IPs, pids, ports, paths, hashes, IDs, code and
  numbers in tables.
- Uppercase tracked mono labels only as small section eyebrows, at most one per
  card.
Spacing and shape: 8px grid, 32px page padding, 20–24px card padding, 16–24px
gaps. Radius 12px on cards and panels, 8px on buttons and inputs, full pills on
chips. Subtle 1px borders, plus a soft shadow only on floating panels.
Severity: always icon + text + color, never color alone. ACT NOW (pink), WATCH
(amber), FYI (teal). Action cards get a light tint of their severity color.
Buttons: one primary (accent fill) per area; secondary is outlined; destructive
actions use a pink outline and need the confirm dialog.
Charts: smooth lines with soft area gradients, muted axes, a hover tooltip, an
average or threshold reference line where useful, and no chart junk. Every chart
also states its key number in text.
Motion: subtle and functional (live dots and new arcs only); everything stops
under reduced motion.

APP SHELL (every screen)
- Custom title bar 38px: SYMBIOT wordmark, machine switcher ("this machine ▾",
  showing laptop and vps-1), global search (Ctrl K), a notifications bell with a
  count, and window controls.
- Replace the top tab row with a collapsible LEFT SIDEBAR (refs 3, 4, 6, 8): icon +
  label, grouped as
  - Overview: Home
  - See: Globe, Services tree, Core, River, Event stream
  - Act: Plans, Rules, Audit log
  - Traffic: Deep inspection, Privacy policies
  - Protect: Modules
  - Learn: Review & label, Training
  - Build: Terminal, Diff & checkpoints, Canvas

  Show counts on items that need attention. Collapsed state is icons only.
- Status bar 26px, simplified: left, the capture pill (CAPTURING / PAUSED / OFFLINE)
  with latency; center, the privacy badge "127.0.0.1 ONLY · NOTHING LEAVES THIS
  MACHINE" (teal, turns amber with a named reason when anything is on); right,
  theme and Simple/Pro. Move the small A/B/LLM indicators into the badge's tooltip.
- A right-hand "Needs you" panel (ref 1) opens from the bell on any screen. It has
  Inbox / Important tabs, a priority + module filter, and severity action cards with
  one primary action each.

PASS 1 — the v1 screens (do these first, at full fidelity, dark and light)
1. HOME
   - Header: "This machine is protected · 2 things need you" with an "updated at" time.
   - A row of 4 KPI cards (ref 1): Events today 1,285 (captured · redacted first),
     Need you 4 (2 act now · 2 watch), Anomalies in the last 60 min 3, Sent off this
     machine 0 B (127.0.0.1 only · 1 remote call blocked). Each has a delta chip or a
     mini sparkline.
   - Main area: an "Activity" chart (events per minute by category over the last
     24 h; Network / Commands / Mic / Agent runs as a segmented control).
   - Below it, two cards side by side: "Top programs by connections" (ranked list
     with counts and verdict chips) and "Destinations by country" (small dotted map
     plus a ranked country list, as in ref 1's revenue-by-region card).
   - Right column: the alert inbox as severity-tinted cards (ref 2 rail) with
     "Block it / Explain / Not a problem".
   - Replace the 16-card "Every page, at a glance" grid with a compact "Health"
     strip of 6 small tiles (Modules 6/10, Checks 24/31, Rules 3/5, Plans awaiting 1,
     Policies 2/3, Training 742/1,000). Every page is still one click away in the
     sidebar.
2. GLOBE (refs 6 and 8)
   - Left panel: tabs Endpoints / Processes; a search box; rows with flag, city,
     domain or "raw IP · no domain seen", program, connection count and verdict chip.
   - Center: a dotted world map (with a toggle to the 3D globe). Home pin <<Kigali>>
     with a pulsing ring; teal arcs; the flagged arc to Sofia in pink.
   - Above the map, a counters strip with the prototype's numbers: "11 endpoints
     this session · 2 flagged".
   - Selecting a destination shows a floating callout on the map, and a right
     detail panel with: WHY FLAGGED (one sentence); evidence as key: value
     (unsigned, parent: cron, first seen today, anomaly score −0.62 vs −0.50); a HOP
     PATH drawn like ref 8 (RW → KE → RU with the unusual country marked by hatching
     and a warning); and actions: Block it (primary), Explain, Not a problem.
   - The note "geoip is computed locally, no lookup leaves the machine" stays visible.
3. ALERT DETAIL + EXPLAIN (ref 4)
   - Title with severity and MITRE tag (T1041 — Exfiltration Over C2 Channel), the
     plain sentence large, then "Why it matters" and "What to do".
   - A "Technical facts" card as key: value (process node pid 3990, executable,
     parent cron, destination 91.207.4.18:4242 Sofia, bytes up / down, rule ID,
     detector isolation forest v3, score).
   - An Explain card with a "Generated locally · llama-3.1-8b" badge, streaming text
     and a "Was this helpful?" thumbs control.
   - An action bar: "Review plan to block" (primary), "Not a problem", "Copy JSON".
4. PLAN VIEW + CONFIRM
   - Left: a list of plans with status chips (Awaiting you / Failed step / Denied).
   - Center: a vertical stepper for "clean up docker images older than 30 days".
     Each step has a status icon, its command in a code block, and DESTRUCTIVE steps
     tinted pink with "frees 4.2 GB".
   - Right: "What will change" and "How to undo", plus the dry-run result.
   - A sticky footer: Run next step (primary), Pause, Cancel.
   - The confirm dialog names exactly what changes, with a typed confirmation for
     destructive steps and an "AI proposed this" provenance line.
5. AUDIT LOG and EVENT STREAM (ref 2 tables)
   - Tabs with counts, filter chips, status chips with icons, mono IDs and IPs, row
     hover, and a right detail drawer.
   - The audit log shows "hash chain verified ✓" in the header.
6. CONNECTIONS
   - The machine switcher dropdown, with laptop and vps-1 each showing status,
     last seen and latency, plus "Add a machine" (pairing code and fingerprint check).

PASS 2 — the remaining screens (same system)
- Modules (refs 3 and 7): left list of module cards with health chips; main area
  has a score ring "24 of 31 checks passed", failing checks as rows with severity,
  the fix command in a copyable code block, and "Apply fix" (opens a plan, never
  applies directly).
- Deep inspection and Privacy policies: ref 2 table + right request-detail panel;
  the consent screen stays the only place interception can be turned on.
- Review & label and Training: label table with row selection; right rail of
  "AI Copilot · suggests only" cards with Approve; dataset progress as a segmented
  bar toward 1,000 (ref 5); model versions as small cards with anomaly-rate
  sparklines.
- Core, Services tree and River (refs 3 and 7): keep the live node graph, but with
  larger readable labels, fewer simultaneous labels (show on hover), a right
  "Selected node" panel with metric tiles and sparklines, and callouts for anomalies.
- Terminal, Diff & checkpoints, Canvas: keep the Warp-style command blocks, but as
  clean cards (header with command, exit code, duration and copy / rerun / explain;
  "REDACTED BEFORE WRITE" chips), and a composer bar like ref 4's.

STATES TO SHOW (at least once each)
- Empty inbox: "All clear. Symbiot is watching — nothing needs you right now."
- Loading and skeleton states.
- Agent offline (pill OFFLINE, cached data labeled "cached").
- Capture paused banner.
- Explain with no model ("Add a model to get explanations — everything else
  works without AI").
- Reduced motion.

RULES
- Keep all existing data, numbers, names and copy unless a rule here changes it.
- No brand names, logos, people or illustrations from the references.
- No invented features; anything that changes the machine goes through plan → confirm.
- Simple mode is the default; Pro shows raw fields expanded.
- Every color-coded state also has text; text meets WCAG AA; focus rings are
  visible (2px accent).
- Show a small "Prototype · demo data" label in the corner.

DELIVER
1. Pass 1 screens in dark and light.
2. A short change list: what changed and why, mapped to the problems above.
3. "Proposed token changes" (if any): name, old value, new value, reason.
```
