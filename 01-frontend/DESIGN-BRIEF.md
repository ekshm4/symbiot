# Symbiot Design Brief (prompt for Claude Design)

The full visual brief for the Symbiot App, written to be pasted into Claude's
Design tool (or handed to a designer). It is built only from this repo: the
tokens and components in `00-foundation/design/`, and the exact copy in each
screen's `product.md`. The screens are grouped in tiers; run them in passes
(Tier 0–2 first, then 3–5, then 6–8) rather than all at once.

Every screen lists the spec it comes from, so a designer can check behavior
and states there.

---

```
Design the Symbiot desktop app: a local-first Linux security & observability
cockpit with the full capability breadth of a mature host-security agent
(the same territory as Wazuh — file integrity, malware and rootkits,
vulnerabilities, configuration hardening, compliance, MITRE ATT&CK, logs,
containers, inventory, response — but for the machines you own, with no
cloud and no central server), a Wireshark-style view of what every app sends
over the network, and a Warp-style terminal cockpit (command blocks, command
palette, AI actions that always wait for your confirmation, dark monospace
aesthetic). Tagline: "See everything. Share nothing." Built for both
non-technical machine owners and engineers: plain language first, the
technical truth always one click away. Never a toy, never a consumer-SaaS look.

DESIGN TOKENS — follow exactly, no invented colors or sizes

Color (dark theme, default):
- Background #0C0B0E · Panels/cards #15141A · Overlays/node bodies rgba(20,18,24,.65)
- Primary text #EDEAE3 · Secondary rgba(237,234,227,.52) · Tertiary/hints rgba(237,234,227,.30)
- Borders rgba(255,255,255,.12) · Soft dividers rgba(255,255,255,.09)
- Accent / brand / "ACT NOW" / anomaly / destructive: #F5256F (hover #FF6398, tint rgba(245,37,111,.12))
- "FYI" / normal / connected / success / local-only: #17A398 (tint rgba(23,163,152,.14))
- "WATCH" / suspicious / paused / anything sending traffic out: #D98E2B (tint rgba(217,142,43,.14))
- Exclude / unknown / disabled: rgba(128,128,128,.14)
- Glow, selected hot: 0 0 26px rgba(245,37,111,.28); selected ok: 0 0 26px rgba(23,163,152,.4)
- Floating panel shadow: 0 6px 20px rgba(0,0,0,.45)
Light theme: background #F2EDE4, panels #FFFFFF, text #17130E (accents unchanged).
Color is never the only signal — every colored state also carries a text label.

Type: 'Space Grotesk' (400–700) for UI, 'IBM Plex Mono' (400/500/600) for
data, code and labels. Uppercase mono labels 11px with 1.5px tracking
("SYMBIOT", "LOCAL PIPELINE — LIVE"). Body 13px; plain-language alert
summaries 15px; code/terminal 13px mono; panel titles 16px/600; view titles
20px/600; hero line 32px/700.

Spacing and shape: 4/8/12/16/20/24px scale · chips 2px radius ·
inputs/buttons 8px · cards/modals 12px · pills fully rounded · title bar
38px · status bar 26px · 32px minimum hit target · 2px accent focus ring on
every interactive element.

Motion: pulsing opacity (1 → .25 → 1, ~1.1s) only on live/capturing dots and
anomaly flags; animated dashed "flow" only on active data edges (canvas,
globe arcs); blinking terminal cursor. Motion shows liveness, never
decoration; transitions ≤ 200ms; everything stops under reduced motion.

Components (reuse, don't invent): TitleBar, ProjectSwitcher, StatusPill,
LocalBadge, OutboundBadge, AgentHealthStrip, RiskBadge (FYI/WATCH/ACT NOW),
LabelChip, Button/IconButton/Toggle/Slider/Segmented, Tabs, CommandPalette,
Panel, DataTable, KeyValueList, EventRow, AlertCard, PlanView,
ConfirmDialog, ConsentPanel, TerminalBlock/TerminalInput, NotebookCell,
RedactedValue, DiffView, CanvasNode/CanvasEdge, HopChain, ProcessRollupRow,
DestinationRow, HistoryBadge, CachedLabel, Modal, Toast, EmptyState,
ModelBadge, ProgressSteps.

===========================================================================
TIER 0 — SHARED SHELL (on every screen)
===========================================================================
- Frameless title bar, 38px: SYMBIOT wordmark, project switcher
  ("this machine ▾ CONNECTED PROJECTS" — one App watching a laptop, a
  Raspberry Pi and a VPS directly, no server in between), tabs, window
  buttons.
- Agent Health strip, a thin bar just under the title bar, separate from
  threat alerts: "Agent healthy" (teal) / "Agent needs attention — the
  Docker watcher can't reach Docker" (amber) / "Agent integrity at risk —
  something changed Symbiot's config" (pink, cannot be dismissed) /
  "Symbiot was stopped unexpectedly at 03:12". Clicking opens an Agent
  Health panel (service, version, kernel, modules, events/s, drops, CPU and
  memory vs budget, storage, last self-check).
- Status bar, 26px: CAPTURING pill (pulsing pink dot) or PAUSED (amber) with
  "net 4 ms · proc 1 ms"; local badge "127.0.0.1 ONLY · NOTHING LEAVES THIS
  MACHINE"; amber outbound badges only while something is on: "CLOUD" (cloud
  AI model), "DEEP INSPECTION ON · 2 apps", "ROUTE PROBES ON", "CLOUD SOURCES
  ON"; theme toggle; Simple/Pro toggle. Kill Switch on → persistent pink
  banner on every screen: "Kill Switch on — internet is cut except the
  allowlist. [Turn off]".
- Command palette (Ctrl+K), Warp-style: "Search actions, tools, views — or
  just say what you want"; fuzzy results mixing commands and every Agent
  tool; 8 recent commands when empty; generated argument form for write
  tools; last row "Ask Symbiot: <text>".
- Offline Agent: data dims, banner "Lost connection to raspberry pi.
  Reconnecting…", and views show "cached · as of 14:02".

===========================================================================
TIER 1 — HOME: ALERTS  (spec: 01-frontend/03-user-layer)
===========================================================================
- Overall line: "All clear" / "3 things to watch" / "2 need you now".
- Alert cards sorted by severity then time: RiskBadge, a large plain "what
  happened" sentence, a smaller "why it matters" line, machine name,
  relative time, "×3" when grouped, one primary action (e.g. "Block it"),
  plus "Explain" and "Not a problem". A technical-details toggle reveals
  rule ID, MITRE technique chip (e.g. "T1059 — Command and Scripting
  Interpreter"), process tree and raw fields.
- Show one card per risk level, and one self-tamper card: "Something tried to
  change or stop Symbiot itself. This is a common first step for attackers.
  Check what did it."
- Empty: "All clear. Symbiot is watching — nothing needs you right now."

===========================================================================
TIER 2 — SIGNATURE VIEWS  (spec: 01-frontend/09-visual-views)
===========================================================================
2a. CORE: radial diagram — NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS,
    SELF-AUDIT → REDACTION → SQLITE → FEATURES → ISOLATION FOREST → ANOMALIES
    into the centre "SYMBIOT — LOCAL OBSERVABILITY CORE · SQLITE · ON-DEVICE
    · YOURS", each stage a clickable pill with a live count; side panel
    "NODE — CLICK ANY PILL".

2b. GLOBE (globe + globe-panels) — the "Wireshark + map" view:
    - ~65% width dark globe; home as a small pulsing ring; strip above it:
      "38 active connections · 212 unique destinations today · 2 flagged".
    - New connection: dot fades in at the destination and an arc draws from
      home with the flow dash, then settles to a faint line while open and
      fades after it closes. A destination already seen today gets a small
      "seen before" tick instead — routine traffic stays calm, first-time
      traffic stands out.
    - Arc and dot colors = the destination's verdict: teal ok, amber watch,
      pink flagged. Private addresses are grouped as "local network", no arcs.
    - Right panel (~35%), tabs ENDPOINTS · PROCESSES.
      ENDPOINTS rows: "Sofia · FLAGGED · node (pid 3990) · 91.207.4.18",
      domain or "raw IP · no domain seen", connections this session, and a
      history badge "first seen today" / "seen 214 times · last 2 h ago".
      PROCESSES rows: program, connection count, a small teal/amber/pink mix
      bar, verdict line — "Chrome · 45 connections · all clean",
      "update-helper · 1 connection · flagged: new country for this program".
      Selecting a program filters the globe to that program.
    - Endpoint detail: domain, IP, owner (ASN), country and city, RiskBadge;
      WHY FLAGGED in one sentence ("update-helper doesn't usually talk to
      servers in this region, and it's using an uncommon port (4444).");
      raw fields behind the details toggle; actions Block it · Explain ·
      Not a problem.
    - HOP PATH (only when route probing is on and a route was measured): a
      chain of country pills "RW → KE → RU" with the unusual hop in pink and a
      reason chip. Never draw a route that wasn't measured.
    - States: waiting for the first connection; GeoIP database missing ("Add a
      GeoIP database in Settings to see locations"); a flagged destination
      mid-animation (the hero screenshot); flood (arcs bundle into a density
      ring around home); reduced motion.
    - Footer: "geoip is computed locally, no lookup leaves the machine".

2c. SERVICES TREE: live parent → child process tree with pid and CPU%;
    flagged rows "⚠ MALICIOUS · QUARANTINE" or "⚠ ANOMALY"; a network
    sub-line under any process talking out ("12 connections · all clean");
    row menu Scan this program · Stop program · Force stop. Footer: "malicious
    modules are flagged locally by the isolation forest on process + network
    features — the LLM explains, it never kills a process on its own."

2d. RIVER: one lane per category (NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS,
    SELF-AUDIT, REDACTION), events drifting across, alerts glowing pink;
    window 1/5/15/60 min.

===========================================================================
TIER 3 — MODULES AND DETAIL VIEWS  (08-feature-views/modules-ui,
            10-module-detail-views, 08-feature-views/compliance-view)
===========================================================================
3a. Modules overview: every module with plain description, state (running /
    off / degraded), "Run now"; cards for config score ("24 of 31 checks
    passed"), vulnerabilities by severity with "Update", secrets with fixes,
    dependency findings, USB devices (Allow once / Always allow / Block),
    Kill Switch (big "Cut off the internet"), health (disk, memory, load,
    temperature). Each row opens its detail view.
3b. File changes: timeline (path, change, program, time, "package manager"
    tag), before/after hashes and redacted diff, watched paths with Add /
    Remove, "Check everything now".
3c. Threat scan: engines (hash lists, YARA, ClamAV), findings with Isolate /
    Quarantine file, scan a file or folder, rootkit checks with plain
    results, add YARA rules; empty "No malware found. Last full check: …".
3d. Kernel watch: grouped sensitive activity (root commands, privilege gains,
    kernel modules, memory reading, fileless execution, foreign eBPF,
    sniffing, crashes); sudo/su shown dimmed "expected".
3e. DNS watch: flagged lookups (random-looking, look-alike of <target>,
    NXDOMAIN storm, beaconing) with a "Why?" breakdown and a dot timeline for
    beaconing; "This domain is fine".
3f. Threat intel lists: lists with counts and sources, import, feeds labeled
    "Feed updates send requests to <host>", lookup box.
3g. Containers: containers with privileged flag and exec sessions, events,
    unused images with "Clean up" → plan "delete 6 images — frees 4.2 GB".
3h. Scheduled tasks: cron and timers in plain words ("every day at 03:00"),
    diffs, run history, suspicious entries linked to alerts.
3i. Log sources: journald and files with rates, decoder tester, SSH and sudo
    summary — "Someone tried 57 passwords on your SSH server from 185.x.x.x
    in 2 minutes. [Block this address]".
3j. Blocks & quarantine vault: tabs Blocks · Locked accounts · Quarantine ·
    History; Unblock / Unlock / Release / Restore / Delete forever (with its
    irreversible confirm); "Take action" menu for manual responses, showing
    refusals like "I won't block your own DNS server — that would cut you off
    from the internet."
3k. System inventory: tabs Hardware · OS · Network · Ports · Packages ·
    Users · Services · Kernel modules; ports marked when reachable from other
    machines ("Port 5432 is open to other machines on your network
    (postgres)."); "Which package owns this file?"; "What changed" since
    1 h / 24 h / 7 days.
3l. Compliance: framework picker, headline "PCI DSS: 18 of 26 mapped
    requirements met on this machine", scope note "Self-check for this
    machine, based on Symbiot's checks. Not a certification.", control table
    with MET / NOT MET / PARTIAL / NOT COVERED chips (text, not just color),
    evidence links, Export report.

===========================================================================
TIER 4 — RESPONSE AND RULES  (04-action-confirm-ui, 08-feature-views/rules-ui)
===========================================================================
4a. Plan View — "AGENT — PLAN → CONFIRM → EXECUTE": goal in quotes
    ("clean up docker images older than 30 days"), requester ("You",
    "Operator · <model>", "Rule <id>"), "Profile: Routine maintenance",
    "step 2 of 4 · confirm required before destructive steps"; numbered
    steps with plain + technical lines, DESTRUCTIVE tags, and states
    (pending dim · awaiting confirm pink outline · running pulse · "✓ RAN"
    teal · FAILED pink · denied struck through); RUN NEXT STEP / Pause /
    Cancel; completion "complete — 4.2 GB freed"; "Draft from Copilot" with
    Adopt.
4b. Confirm dialog: what will happen, whether it can be undone, confirm.
4c. Rules: list with mono rule summary (`network_dest regex :(4242|31337)$`),
    mode chip, matches, enabled; + NEW RULE form with a YAML tab (Pro);
    Validate / Test; built-ins read-only with Clone; AI drafts arrive disabled.
4d. Audit log: append-only table — actor, time, input, result; chain verified.

===========================================================================
TIER 5 — DEEP INSPECTION CONSOLE (the Wireshark part)  (08-feature-views)
===========================================================================
5a. Watched apps: every app with network activity — Not watched · Watched ·
    Deep inspection on · n bypassed domains; "Watch this app" explains
    "Symbiot will see which sites Chrome talks to. Encrypted content stays
    private unless you turn on deep inspection."; note about QUIC.
5b. Turn on deep inspection (consent screen, one app at a time): the exact
    text "Turn on deep inspection for Chrome? Symbiot will create a private
    certificate that only exists on this machine and add it to: <list>…",
    the list of trust stores, an "I understand…" checkbox gating a
    human-only confirm, and after enabling: bypass list, pinning notices
    ("<domain> refuses inspection … lets it through untouched"), "Turn off
    and remove certificate".
5c. Traffic inspector: live table DOMAIN · IP · METHOD · SIZE · STATUS;
    "(no http) raw socket" rows; REQUEST DETAIL with COMPONENTS, REQUEST
    HEADERS, RESPONSE HEADERS and RedactedValue pills; footer "every request
    is captured with bodies + secrets redacted before write · click a row to
    inspect its components and headers"; Block domain / Create policy.
5d. Privacy policies: per-app strip / rewrite / block rules, BEFORE/AFTER
    two-column preview with kept / stripped / rewritten / blocked marks,
    dry run vs enforce, "policies run in the local capture proxy · the
    copilot can draft a policy but never enables one — you flip the switch."
5e. Encrypted DNS: resolver presets or custom https URL, scope (these apps /
    whole machine), failure choice in plain words, confirmation "Your DNS
    lookups now go through an encrypted resolver (<name>). Your network
    provider can't see which sites you look up."
5f. Event stream — "EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)",
    "1,284 EVENTS TODAY", filter chips, pause with "<n> new".

===========================================================================
TIER 6 — ML, MEDIA, CANVAS  (08-feature-views, 07-canvas-builder)
===========================================================================
6a. ML: REVIEW & LABEL — YOUR CLICK COMMITS (TIME, TYPE, SUMMARY, LABEL;
    NORMAL / SUSPICIOUS / ANOMALY / EXCLUDE); "AI COPILOT — SUGGESTS ONLY";
    DATASET HEALTH "742 / 1,000 to unlock training"; 01 EXPORT DATASET →
    02 TRAIN ISOLATION FOREST → "ISOLATION FOREST · 200 TREES · ANOMALY RATE
    3.1% · WEIGHTS → ~/.symbiot/models/v4"; model versions; footer "CAPTURE
    AND TRAINING ARE SEPARATE STEPS — RAW DATA NEVER AUTO-PROMOTES. WEIGHTS
    NEVER LEAVE THIS MACHINE."
6b. Media: EDIT VIDEO (none / blur / replace, blur strength, frame delay,
    mirror) and EDIT AUDIO (input, gain, noise suppression, routing,
    monitor), plus the camera/mic access log.
6c. Canvas: nodes SYSTEM (cam · mic · kernel), MY APP, CHROME, VIDEO CALL,
    SHELL, AUDIO OUT with animated dashed edges when data flows; palette
    DOCKER, POSTGRES, VPN, USB CAM, CRON; hint "scroll to zoom · drag empty
    space to pan · drag a node's ◦ onto another to connect".

===========================================================================
TIER 7 — DEVELOPER COCKPIT (Warp parity)  (06-terminal-and-coding-ui)
===========================================================================
7a. Terminal blocks: header "20:01:12 · table · exit 0 · 88 ms"; a table
    block (`ls -la`), a JSON block, a redacted block (`env | grep AWS` →
    "REDACTED BEFORE WRITE" pills), a failing block with amber exit code and
    Explain; per-block copy / rerun / Explain; input "run a command — or
    just say what you want" (`!` forces shell, `#` forces AI).
7b. Diff & checkpoints: diff with a one-sentence explanation, Apply, and a
    one-click Undo to the checkpoint; sandbox label "Commands the AI runs are
    sandboxed: it can change your project, but can't see your keys or change
    Symbiot."
7c. Coding task: plan (3–7 steps) with live states, then "I changed 2 files
    to check the email format before sign-up. Tests pass (14/14). You can
    undo this with one click."
7d. Saved commands & notebooks (Symbiot's local Warp Drive): library panel
    with search and tags, parameter form before running, notebooks with
    Markdown and command cells (Run cell / Run all), label "Saved on this
    machine only · never synced", Export / Import.

===========================================================================
TIER 8 — SETTINGS, CONNECTIONS, AI, HEADLESS
===========================================================================
8a. Execution profiles: "Profile: Routine maintenance"; Read only / Routine
    maintenance / Full control with their category → auto / confirm /
    denied tables; custom copies with the guard "Auto isn't allowed for
    'Delete files' — it contains actions that can't be undone."
8b. Storage & retention: Agent storage use and history limits ("The audit log
    is always kept for at least 90 days."), App local data with Clear.
8c. Route probing (off by default): "Route probing sends a few small test
    packets once to each new server to see which countries your traffic
    passes through. None of your data is sent. Probes stop while the Kill
    Switch is on." — human-only switch.
8d. Cloud sources (off by default): add AWS / Azure / Google Cloud /
    Microsoft 365 / GitHub with a read-only credential, Test, Enable;
    credential fields write-only ("stored on the Agent").
8e. Connections: project switcher ("this machine · 6 nodes", "raspberry pi ·
    3 nodes", "4 VPS · orchestrated"), connection health, paired devices with
    role, fingerprint "3F2A 91C0 …", last seen, Revoke access; "Add machine"
    shows `sudo symbiot pair --role owner`.
8f. AI: model settings (local vs cloud labeled, which model does which job)
    and the AI activity list (role, model, local/cloud, tools used, plans).
8g. Headless CLI (for a Pi or VPS over SSH — design as a terminal mock):
      Symbiot is protecting this machine. 0 alerts need you. Capture on · net 0.4 ms · proc 0.2 ms.
      Agent integrity: OK
      [WATCH] 185.220.101.7 tried 57 SSH passwords in 2 minutes
      Try: sudo usermod -aG symbiot $USER
      Confirm with: symbiot plans confirm 7Q2M

NOT IN THIS DESIGN (decided in decisions-log.md):
- A central manager / fleet / cluster tier (D-048 rejected — several Agents
  connect directly to one App instead).
- Windows and macOS Agents (D-052 deferred after v1).
- Cloud-synced command libraries like Warp Drive (D-049 rejected — local
  saved commands instead, D-050).
Compliance (D-046), cloud sources (D-047) and route probing (D-045) are in
the design but still Proposed; mark those screens as "pending decision".

CONSTRAINTS
- Use the quoted copy verbatim — it is the product's real language.
- Every risk/state color is paired with its text label.
- Anything that sends data off the machine is amber and labeled while on.
- Restrained and technical: no gradients as decoration, no mascots, no
  rounded consumer look — closer to a terminal, IDE or SIEM console.
- Dark first; light theme from the same tokens when asked.
```
