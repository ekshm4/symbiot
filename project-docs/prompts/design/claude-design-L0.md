# Claude Design — L0 discovery prototype

**Serves:** discovery: the L0 prototype tested with charter users (`10-discovery/DEMO-BUILD.md` §2)
**Inputs:** this prompt; values from `00-foundation/mocks/fixtures.md`; tokens from `00-foundation/design/design-tokens.md`
**Outputs:** one clickable prototype, versioned v0.1, v0.2, …
**Gate:** Ek tests it with 5 users per round; changes come from `prompts/discovery/prototype-round-review.md`

Paste everything inside the box into Claude Design. Change only the lines marked
`<<…>>`.

```
Design a clickable desktop-app prototype for SYMBIOT, a local-first Linux tool that
shows what every program on your machines is doing, explains anything unusual in
one plain sentence, and lets you stop it safely. Tagline: "See everything. Share
nothing." Audience: developers who run Linux and look after a server or two, and
who are not security specialists. It must feel like a serious engineering tool —
dark, monospace data, live — never a consumer toy.

THIS IS A TEST PROTOTYPE, NOT THE FULL APP. Build only the screens and clicks below.
Anything else may be a dead end. Show a small fixed label "Prototype · demo data" in
the bottom-right corner on every screen.

TOKENS (exact; no other colors)
Background #0C0B0E · panels #15141A · text #EDEAE3 · secondary rgba(237,234,227,.52)
· borders rgba(255,255,255,.12) · ACT NOW / accent #F5256F · OK / local-only #17A398
· WATCH / sending out #D98E2B. Fonts: Space Grotesk (UI), IBM Plex Mono (data,
labels; uppercase 11px with 1.5px tracking). Title bar 38px, status bar 26px, radius
8px buttons / 12px cards. Every colored state also has a text label.

DATA (use exactly)
Machines: "laptop" (this machine) and "vps-1".
Home: <<Kigali, Rwanda>> (pulsing ring, note "geoip is computed locally, no lookup
leaves the machine").
Destinations today: Frankfurt, Ashburn, Amsterdam, Singapore, São Paulo (ok, teal),
plus one FLAGGED: 91.207.4.18:4242, Sofia, Bulgaria, raw IP, no domain seen.
Flagged program: /tmp/.sysupd (pid 3990), unsigned, started by cron, first time
ever seen, new country for this program, anomaly score −0.62 (threshold −0.50).
Alert: ACT NOW — "An unknown program started by a scheduled task is sending data to
a server it has never used." Why: "unsigned file in /tmp, started by cron, new
country". To do: "Block the address, then check the cron entry."
Chrome: 45 connections, all ok. update-helper: 1 connection, WATCH ("new country for
this program"). symbiotd itself: marked "self".
vps-1: 57 failed SSH logins from 185.220.101.7 in 2 minutes, then one success
(ACT NOW).
Status bar badge: "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE" (teal).
Model badge on AI text: LOCAL.

SCREENS AND CLICKS (one per test task)
1. Home / alerts inbox (task "Is this laptop OK right now?"): title bar with SYMBIOT
   wordmark, project switcher (laptop ▾), status pill CAPTURING with pulsing dot;
   alert cards with RiskBadge, the plain sentence large, why, to do, primary button
   "Block 91.207.4.18", secondary "Explain" and "Not a problem".
2. Globe (task "Which program talks to the most places?"): globe with home ring,
   teal arcs, one hot arc to Sofia; strip "38 active connections · 12 unique
   destinations today · 1 flagged"; side panel tabs ENDPOINTS / PROCESSES.
3. Destination detail (task "Find out why it was flagged"): domain/IP, ASN, country,
   RiskBadge, WHY FLAGGED sentence, evidence list (unsigned, cron parent, first seen,
   score), actions Block it / Explain / Not a problem. Pro view shows raw fields.
4. Plan + confirm (task "Stop it without breaking anything"): plan view listing the
   one step "Block 91.207.4.18 (outbound, all programs)", effect, "how to undo",
   DRY RUN result, then a confirm dialog that names exactly what changes. After
   confirm: toast "Blocked · Undo" and the arc turns grey.
5. Privacy check (task "How do you know Symbiot isn't sending your data?"): clicking
   the status-bar badge opens a panel listing every feature that could use the
   network, all OFF, and Settings → AI model showing "Local model · nothing sent".
6. Server (task "Now check your server"): project switcher → vps-1; inbox shows the
   SSH alert with the same card layout.
7. Undo (task "Undo what you did"): Audit log with the block entry (who, when, what,
   undo button) and a Blocks list with an Unblock action.
8. File changes (task "What changed in system settings this week?"): a simple list
   of /etc changes with program and time. (Can be shallow.)

States to include: empty inbox ("All clear. Symbiot is watching — nothing needs you
right now."), Explain streaming text, reduced-motion (no flowing arcs).
Do not add: canvas, media, terminal, ML labeling, compliance, settings pages beyond
item 5.
```

After each round, keep the previous version and record changes in
`10-discovery/DEMO-BUILD.md` §2.4.
