# Mock: `mock-agent` (fake Symbiot Agent for App builders)

**Purpose:** lets every App section be built and tested with no real Agent,
no root and no eBPF.
**Owned by:** 00-foundation (built first, before App sections start).
**Location in repo:** `tools/mocks/mock-agent/`

## Must do

1. Speak `app-agent-protocol.md` v1 over a Unix socket (path via
   `--socket`, default `/tmp/symbiot-mock.sock`) and optionally over TCP
   without TLS (`--tcp 127.0.0.1:47443`, test only).
2. Implement every method in `tool-api.md` §1.
3. Serve a tool registry loaded from `fixtures/tools/*.json` (descriptors
   for every tool named in all Agent `SECTION.md` files).
4. Replay events from a fixture scenario (`--scenario <name>`, see
   `fixtures.md`) at real or accelerated speed (`--speed 1..100`).
5. Emit alerts and plans from the scenario on schedule.
6. Implement the plan lifecycle faithfully: gates from the active profile,
   `awaiting_confirm`, confirm/cancel/pause, step results from fixtures.
7. Enforce `operator-permissions.md` (so App AI features are tested against
   real denials).
8. Support fault injection: `--drop-after <sec>`, `--latency <ms>`,
   `--fail-tool <name>`, `--slow-subscriber`.
9. Handshake returns role from `--role owner|viewer`.

## Must not do

- Touch the OS, load eBPF, or require root.
- Contain any real detection logic.

## Tech

Rust binary (reuses contract types crate) **or** Node script — decided in
its own tech spec; must start in < 1 s.
