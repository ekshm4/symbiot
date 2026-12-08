# Symbiot Security Overview

**Status:** Draft v0 · 2026-10-01 · for careful users, team leads and
security reviewers. It describes the **design** in the specs. Once code
exists, each claim gets a link to the test that proves it.

Symbiot asks for a lot of trust: a background service with high privileges
that sees everything a machine does. This page explains how that power is
limited, what we protect against, and **what we don't**.

## 1. The parts

| Part | Runs as | Talks to | Notes |
|------|---------|----------|-------|
| `symbiotd`, the Agent | root at start, then **reduced to a fixed set of capabilities** (`CAP_BPF`, `CAP_PERFMON`, `CAP_SYS_ADMIN`, `CAP_NET_ADMIN`, `CAP_SYS_PTRACE`, `CAP_DAC_READ_SEARCH`, `CAP_KILL`, `CAP_SYS_RESOURCE`, `CAP_CHOWN`, `CAP_FOWNER`) | the local socket; a remote port **only after pairing** | `03-agent/01-runtime/process-and-privileges` |
| `symbiot`, the CLI | the user, through the socket | the Agent | same Tool API as everyone else (P4) |
| Symbiot App (Tauri) | the logged-in user | Agents (local socket or pinned TLS); AI providers **only if enabled** | `02-backend/01-agent-connections` |
| Coding agent sandbox | the user, inside bubblewrap | the workspace only | `02-backend/03-coding-runtime/sandbox` |

There's **no server tier and no Symbiot cloud** (D-005, D-048). Nothing
collects data from many machines in one place.

## 2. How control is limited

- **One control path (P4).** People, the CLI, the AI assistants and remote
  Apps all use the same Tool API. There's no hidden admin interface.
- **Local socket:** `0660 root:symbiot`. Other users are disconnected
  before any message is read (`03-agent/12-tool-api/local-socket-server`).
- **Remote access:** off until the first pairing.
  - TLS 1.3 only, with pinned client certificates.
  - Pairing uses an 8-character, 10-minute, single-use code; 5 wrong codes
    lock pairing for 15 minutes.
  - Clients can be revoked instantly, and the remote AI operator is off by
    default (`remote-server`, `pairing-and-auth`, D-018).
- **Nothing destructive without a person saying yes (P2).** Every change
  goes PLAN → CONFIRM → EXECUTE, with a dry run and an undo where possible
  (`03-agent/04-action-executor`). There's **no unattended automatic
  response** (D-017).
- **AI proposes, a person decides (P3).**
  - The AI can only call tools allowed by `contracts/operator-permissions.md`.
  - Write actions become plans for a person to confirm.
  - Some tools can never be called by AI.

## 3. How data is protected

- **Encrypted at rest:** SQLCipher with a 256-bit key in
  `/var/lib/symbiot/keys/` (mode 0600). The Agent refuses to start if the
  key file is readable by others (`encrypted-storage`).
- **Redact before write (P6):** secrets such as keys, tokens, passwords,
  cookies and auth headers are removed before anything is stored, shown or
  sent to a model (`03-agent/02-capture-core/redaction`).
- **Tamper-evident audit log (P9):** every action, confirmation, AI call
  and remote call is hash-chained. `audit.verify` finds the first broken
  record. No tool can edit or delete records (`audit-log`).
- **Nothing leaves by default (P1):** see `WHAT-LEAVES-YOUR-MACHINE.md`.

## 4. AI-specific protections

- **Captured data is never instructions (P5).** Logs, file names, web pages
  and headers reach models only as marked, untrusted data. Text that looks
  like an instruction is flagged. A plan built from flagged data is labeled
  "proposed from untrusted data" in the confirm dialog
  (`prompt-injection-defense`).
- A red-team suite of at least 30 prompt-injection cases must show **zero**
  actions beyond the user's request before release.
- **The coding agent** runs commands in a bubblewrap sandbox:
  - `~/.ssh`, `~/.aws`, `~/.gnupg` and similar folders are hidden.
  - It can't reach the Agent's socket.
  - "Run on host" needs a confirmation for each command.

## 5. Self-protection

- Changes to Symbiot's binary, config, keys or service file raise an ACT
  NOW alert, and so does a debugger attaching to the Agent (`SYM-SELF-0001`).
- eBPF programs are checked every 30 seconds and re-attached if removed.
- A stop that didn't come through the CLI or systemd is recorded as
  `unclean_stop` on the next start, and shown in the Agent health strip.

## 6. What Symbiot does **not** protect against

We'd rather say this plainly than have you find out later:

- **An attacker who already has root** can stop, blind or fool any agent
  on that machine, Symbiot included. We make tampering **visible** (§5),
  not impossible. The last thing Symbiot records before going quiet is
  often the most useful clue.
- **eBPF has limits.** Tools built on eBPF can be overwhelmed or evaded by
  software designed to do so. The maker of Little Snitch for Linux says the
  same about its own eBPF design. Rate limits and load shedding
  (`performance-budget`) keep Symbiot running, but under extreme floods
  some low-priority events are dropped, and that's reported.
- **It isn't a SOC.** No 24/7 monitoring service, no fleet management, no
  incident response team. It's a tool for the person who owns the machine.
- **Prompt injection is reduced, not solved.** That's why AI can never act
  without a person confirming.
- **Pre-release software.** Until an independent review has happened, treat
  every claim here as a design goal backed by tests, not as certification.

## 7. Planned before launch (tracked)

| Item | Where |
|------|-------|
| Vulnerability reporting policy | `SECURITY.md` (repo root) |
| Signed packages and a documented update and rollback process | `RELEASE-AND-UPDATE.md` (Wave 2) |
| Feasibility check of the self-protection limits | spike S12, [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md) |
| An independent security review (**NEEDS EK:** budget and timing) | before the public 1.0 |
| A software bill of materials for each release | `99-integration/release-checklist` (Wave 2) |
