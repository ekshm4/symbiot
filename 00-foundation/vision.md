# Vision

> **See everything. Share nothing.**
> Every event captured, labeled and learned — without leaving this machine.

## What Symbiot is

Symbiot is a local-first security and observability cockpit for Linux,
with AI agents built into every part of it. It watches what a machine does
(processes, network, files, devices, logs), detects threats, explains them in
plain language, and lets a human — or an AI acting on the human's behalf —
respond safely.

It is also a working environment: a Warp-style terminal and a coding agent
live inside the same cockpit, watched by the same security layer.

## The gap it closes

Cybersecurity engineering and software engineering are locked behind
expertise. Most people cannot read an auditd log, a CVE score or a process
tree — so they are unprotected, or they depend on cloud products that ship
their data elsewhere.

Symbiot closes that gap without dumbing anything down:

- **Non-coders** get plain answers: *what happened, why it matters, what to do* —
  and one-click, confirmed actions.
- **Engineers** get the full technical depth: raw events, rule IDs, MITRE
  tags, process trees, headers — always one click away, never hidden.
- **Both** get an AI that can explain, suggest and act — but never act
  destructively without a human saying yes.

## Who it is for

| User | Needs | Symbiot gives |
|------|-------|---------------|
| Non-technical owner of a Linux machine | "Am I safe? What do I do?" | plain alerts, risk labels, guided one-click actions |
| Developer | protect laptop, keys, repos, dependencies | secret scan, dependency scan, coding agent, terminal |
| Security-curious learner | understand what is happening | explain-this on every event, technical view |
| Engineer with a few machines (laptop, Pi, VPS) | one cockpit for all | App connects to several Symbiot Agents |

This table is the long-term audience. **v1 is designed for one primary
persona**, a developer who also runs a server, with a team lead as the
buyer. See `10-discovery/PERSONAS.md` (D-062). **v1 is built in three
increments**: walking skeleton → See → Stop, and the server. Everything
else returns from `20-increments/RETURN-QUEUE.md` when users ask for it
(D-063, D-064).

## Product shape

Two products, joined only by contracts:

- **Symbiot Agent** (`symbiotd`) — headless Rust daemon. Captures (eBPF),
  analyzes, detects, responds, stores. Runs with or without the App.
  Has a CLI (`symbiot`).
- **Symbiot App** — Tauri desktop cockpit. Connects to one or more Agents.
  Shows everything, hosts the AI layer (Copilot and Operator), the coding
  agent, the terminal and the canvas.

## Pillars

1. **Local-first** — nothing leaves the machine unless the user turns it on,
   and the UI always shows when something does.
2. **Live, not polled** — eBPF sees events as they happen.
3. **Complete** — the full breadth of a mature host security agent
   (file integrity, malware, config checks, vulnerabilities, logs,
   containers, inventory, syscalls, response), plus what developers need
   (secrets, dependencies, DNS threats, USB control, kill switch).
4. **Agentic** — every capability is a tool an AI can call, through the same
   path a human uses.
5. **Understandable** — plain language first, technical truth always visible.
6. **Light** — the Agent stays small; the App can be closed without reducing
   protection.
7. **Tech aesthetic** — it looks and feels like a serious engineering tool
   (dark, monospace, live streams, Warp-style blocks), not a toy.

## What success looks like (v1)

- A non-coder installs Symbiot, skips all configuration, and is protected.
- When something suspicious happens they get one sentence they understand
  and a button that fixes it — after they confirm.
- An engineer can open any alert and see the exact raw evidence.
- An AI can operate every feature, and every AI action is visible and logged.
- The Agent runs on a laptop, a Raspberry Pi and a VPS; one App sees all three.
