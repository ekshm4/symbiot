# Demo Build

**Status:** Draft v0 · 2026-10-01 · decision **D-057** (Proposed)

This file says exactly which demos exist, how each is built, and what is
real and what is staged. The landing page, the launch video, the
interviews and live calls all show the same thing.

The first level, **L0**, isn't a sales demo. It's the **discovery
prototype**: the thing we test with charter users, change every week, and
then throw away. Cagan's advice (*Inspired*, ch. 18, 21, 28) is that a
high-fidelity prototype tested with real users comes before engineering,
and that a prototype must never quietly become the product.

## 1. Three levels, built in this order

| Level | What | Built from | Real? | Used for | When |
|-------|------|------------|-------|----------|------|
| **L0** | Clickable prototype | Claude Design / HTML from `01-frontend/DESIGN-BRIEF.md` + fixture data | Nothing is live. All data comes from fixtures. | Prototype tests (`INTERVIEW-AND-TEST-GUIDE.md` §3), waitlist page screenshots | Weeks 2–7 of discovery |
| **L1** | Fixture-driven App | The real Tauri v2 App + real screens, fed by `mock-agent` replaying fixtures (`SYMBIOT_DEMO=1`) | The UI is real; the Agent is simulated | Launch video, screenshots, README GIF | After the scope freeze (D-061) |
| **L2** | Live demo machine | The real `symbiotd` v0.1 on a throwaway Ubuntu 24.04 VM + a scripted scenario | Everything is real; only the "attack" is staged | Live calls, meetups, buyer demos | Once the Agent's v0.1 sections pass their checks |

## 2. L0: the discovery prototype

### 2.1 Screens

Build only what the test tasks need (`INTERVIEW-AND-TEST-GUIDE.md` §3.3).
Everything else can be a dead end, which is a feature: "what did you
expect here?"

| Task | Screens to build (Design-Brief tier) |
|------|--------------------------------------|
| T1 Is this laptop OK? | Tier 0 shell + status bar; Tier 1 alert cards (home) |
| T2 Which program talks most? | Tier 2 Globe + Services Tree |
| T3 Why was it flagged? | Tier 2 globe-panels (why flagged, per-program list, hop chain); Tier 1 details view |
| T4 Stop it safely | Tier 4 plan view + confirm dialog |
| T5 Is Symbiot sending my data? | Tier 0 status-bar badge; Tier 8 model settings (local vs cloud) |
| T6 Check your server | Tier 0 project switcher with "laptop" and "vps-1" |
| T7 Undo | Tier 4 audit viewer; Tier 3 blocks-and-quarantine vault |
| T8 What changed this week? | Tier 3 file-changes view |

### 2.2 Data

Use the fixtures from `00-foundation/mocks/fixtures.md` so that L0, L1 and
the tests all agree:

- `sysupd_exfil` (the flagged program)
- `globe_session` and `destinations_mix` (the map)
- `process_rollup` (per-program lists)
- `route_hops` (hop chain)
- `ssh_bruteforce` (the server)
- `cron_persistence`

**NEEDS EK, one home location:** `globe_session` uses Paris as home, but
`route_hops` starts in Rwanda (RW). Pick one for every demo. The
recommendation is Kigali, which matches the route fixture and the
founder's story. Update the fixture's home point; nothing else changes.

### 2.3 How to build it

1. Paste `prompts/design/claude-design-L0.md` into Claude Design (or use
   it for an HTML artifact). It already has the tokens, the fixture values
   and the 8 screens. The full `DESIGN-BRIEF.md` stays the reference for
   later increments.
2. Wire clicks between screens for T1–T8 only.
3. Add a small "Prototype · demo data" label in the corner. It's always
   visible (honesty rule §4).
4. Publish it as a link that can be shared in remote sessions. Keep each
   round's version: v0.1, v0.2, …

### 2.4 Version log (fill in after each round)

| Version | Date | Round | What changed | Why (finding IDs) |
|---------|------|-------|--------------|-------------------|
| v0.1 | | — | first build | — |

## 3. The 60-second script

The same beats in L0 (clicked by Ek), L1 (recorded) and L2 (live).

| Time | On screen | Voice-over (draft) | Spec |
|------|-----------|--------------------|------|
| 0–10 s | The Globe, live arcs, counters; status bar reads "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE" | "This is everything my laptop is talking to, right now, and none of it leaves this machine." | `09-visual-views/globe`, `01-ui-shell/status-bar` |
| 10–20 s | A new red arc: `/tmp/.sysupd` → 91.207.4.18:4242 (Sofia), first time ever | "A program I've never seen just connected somewhere new." | `03-agent/03-event-pipeline/known-destinations-cache`, `globe` |
| 20–35 s | Click → side panel: why flagged (unsigned, started by cron, new country, ML score −0.62), the program's other connections, hop chain | "Symbiot shows me why, with the evidence one click away." | `09-visual-views/globe-panels`, `03-agent/03-event-pipeline/process-network-rollup`, `hop-path-routes` |
| 35–45 s | Explain: one plain sentence, model badge LOCAL | "In plain words: an unknown program started by a scheduled task is sending data to a server it has never used." | `02-backend/02-ai-engine/explain-this`, `privacy-guard` |
| 45–55 s | Block → plan view (what changes, how to undo) → Confirm | "Nothing happens until I say yes, and I can undo it." | `04-action-confirm-ui/plan-view`, `confirm-dialogs`, `03-agent/08-response-modules/response` |
| 55–60 s | Audit entry; arc turns grey; badge still "nothing leaves" | "Logged. Done. Still private." | `04-action-confirm-ui/audit-viewer`, `03-agent/04-action-executor/audit-log` |

**Risk:** the hop chain depends on **D-045 (Proposed)** and spike **S11**.
If either isn't settled, cut the hop chain from the 20–35 s beat. The
script still works without it.

**The 3-minute version adds:** the server view (`ssh_bruteforce` on
`vps-1`), the headless CLI (`symbiot` output design), and the Deep
Inspection consent screen. The coding agent and terminal are added only if
H3 passes (`VALIDATION-PLAN.md`).

## 4. Honesty rules (all levels)

1. Show only what is in `MVP-SCOPE.md`, or label it "coming later" on
   screen.
2. L0 and L1 always show "demo data". L2 says "staged scenario" in the
   voice-over or caption.
3. AI answers are generated live, or captioned "recorded answer".
4. No invented user counts, testimonials, logos or press. References are
   used only from charter users who said yes in writing.
5. The staged "attack" is harmless: a script that connects to a host **we
   own**, and a cron line that runs `true`. No real malware, ever, and no
   third party's servers.
6. Never show a feature working that is only a mock-up while implying it
   ships today.

## 5. L1: the fixture-driven App

- **When:** L1 is what step 1 (frontend) and step 2 (backend) of each
  increment produce: the real App on `mock-agent` (D-063,
  `20-increments/`).
- **Repo:** the App is Tauri v2 (D-003). The existing `symbiot-1.0` repo is
  Electron, so L1 starts as a **fresh Tauri repo**. Only UI pieces that fit
  the specs are ported from `symbiot-1.0`.
- **Demo mode:**
  - `SYMBIOT_DEMO=1` makes `02-backend/01-agent-connections/agent-client`
    connect to `mock-agent` (`00-foundation/mocks/mock-agent.md`) playing a
    `scenario.yaml` timeline.
  - The fixed seed and the `_t_ms` offsets make every run identical.
  - `symbiot-demo reset` restarts the timeline.
- **Release safety (D-057):** release builds exclude demo code and
  fixtures. A check that fails the release if they're present is
  added to `99-integration/release-checklist` in Wave 2, together with the
  `99-integration/demo-mode` spec.

## 6. L2: the live demo machine

- A VM snapshot: Ubuntu 24.04, `symbiotd` installed and paired with the
  App, notifications off, clock synced.
- `demo/run.sh` (stored with the VM, not in a release) runs the scenario:
  1. start `/tmp/.sysupd` from cron
  2. connect to the demo host
  3. later, 57 failed SSH logins from a second VM we own
- Reset means rolling back to the snapshot (under 1 minute).

## 7. Capture kit (L1)

- Recording: 1920×1080, 60 fps, motion on, App zoom 110%, a clean desktop.
- **8 stills**, each with a caption, for the landing page, README and
  launch:
  1. Globe live
  2. new red arc
  3. why-flagged panel
  4. Explain
  5. plan view
  6. audit entry
  7. server view
  8. "nothing leaves" badge close-up
- README GIF ≤ 8 MB (the 60-second loop, sped up).
- Voice-over script = §3. Subtitles are burned in, because many people
  watch muted.

## 8. Live-demo checklist (L2)

- [ ] Snapshot restored; App paired; `symbiot status` is green
- [ ] Notifications and other apps closed; screen size 1080p
- [ ] Offline fallback: L1 recording on the desktop
- [ ] Demo host reachable; second VM ready for the SSH beat
- [ ] Run once, end to end, before the call

## 9. Done when

- Each level starts from cold in under 2 minutes.
- It gives the same result 3 runs in a row.
- L1 needs no network at all.
- Every beat in §3 traces to a spec (the table is up to date).
- L0 version log is filled in for every round.
