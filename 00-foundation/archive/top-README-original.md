# Symbiot — Full Documentation Set

**See everything. Share nothing.** A local-first security and observability
cockpit for Linux, agentic throughout, that bridges cybersecurity and
software engineering for people who don't code — without hiding the technical
truth from those who do.

This set is spec-only: `product.md` (what/why, testable behavior, plain
language) + `tech.md` (greenfield plan, one named test per behavior) per
feature, following `00-foundation/spec-template.md`. It is written so an AI (or
human) build agent can implement any one section cold, from that section plus
the `00-foundation` contracts it names — nothing else.

## Layout

| Folder | What | Sections | Specs |
|--------|------|---------:|------:|
| `00-foundation/` | Vision, principles, decisions, **contracts**, design tokens, mocks, process | — | — |
| `agent/` | **Symbiot Agent** (`symbiotd`): capture, analysis, detection, response, storage, Tool API, CLI | 13 | 65 |
| `app/` | **Symbiot App** (Tauri + React): cockpit, AI layer, coding agent, canvas, views | 9 | 52 |
| `99-integration/` | Wiring, end-to-end + multi-agent tests, packaging, release | 1 | 5 |
| | | **23** | **122** |

## Read order for a build agent
1. `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`
2. Your section's `SECTION.md`
3. The contracts and mocks it names
4. Each spec in the section's build order

`00-foundation/agent-handoff-guide.md` has the exact kickoff prompt and the
return-note format for when something is unclear.

## Independence
Sections never depend on each other's code — only on `00-foundation` contracts,
with fakes/mocks for standalone testing. Two internal-interface contracts
(`agent-internal-interfaces.md`, `app-feature-interface.md`) keep the Agent's
and App's own sections decoupled. `99-integration` is the only section that
wires real parts together.

## Build order
`00-foundation` (contracts + mocks) → `agent/*` and `app/*` in parallel →
`99-integration` last.

## Status before implementation
`00-foundation/decisions-log.md` still has Proposed decisions. A section may not
be handed to a build agent while it depends on a Proposed decision (see
`00-foundation/definition-of-ready.md`). Accepting or amending those is the next
step. Changes made to `00-foundation` while writing the Agent and App docs are
recorded in `00-foundation/CHANGES-batch2.md` and `CHANGES-batch3.md`.

## Sources
- The standalone prototype (`Symbiot_App__standalone.html`) — every feature it shows is specced.
- Wazuh (`wazuh/wazuh` @ `6513e55`) and Warp — **clean-room references only**, used by the planning agent via `00-foundation/reference-map.md`; no code or content copied. Build agents do not read that file.
