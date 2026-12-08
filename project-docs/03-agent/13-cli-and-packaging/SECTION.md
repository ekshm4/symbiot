# Section: 03-agent/13-cli-and-packaging

**Formerly:** `agent/13-cli` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The `symbiot` command: everything the App can do, from a terminal — status, events, alerts, scans, watches, rules, plans and confirmations — plus pairing and installation as a system service. It makes the Agent fully usable on headless servers.

## Owns
- `crates/symbiot-cli/`
- `packaging/ (deb, rpm, PKGBUILD, systemd units, install scripts)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/tool-api.md` | 1.0.0 |
| `00-foundation/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |
| `00-foundation/contracts/auth-and-pairing.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-015, D-022 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-agent.md` (CLI is tested against mock-agent, not the real daemon)
- Throwaway VMs (Ubuntu 22.04/24.04, Debian 12, Fedora 40, Arch) for packaging tests

## Specs in this section (build order)
1. `commands/` — A friendly command set over the Tool API with plain output by default and `--json` for scripts.
2. `headless-confirmations/` — Review and confirm plans from the terminal, with the same plain 'what will happen / can I undo it' information as the App — and no way to blanket-approve destructive steps.
3. `install-and-service/` — Package Symbiot for the supported distros, install it as a hardened systemd service with the `symbiot` group, and uninstall it cleanly.
4. `cli-output-design/` — What every command prints: plain first line, readable risk labels, stable tables, "Try:" hints, plans that never run silently, clean `--json`. *(new in the rebuild)*

## Tools exposed
None.

## Section budget
CLI start to first output < 150 ms; binary < 15 MB.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Every tool in the fixture registry is reachable via `symbiot tools call`
- [ ] The three prototype commands work as documented
- [ ] Install → run → uninstall leaves no Symbiot files, groups (optional keep), nftables tables or CA certificates behind
- [ ] Golden output files exist for every command in plain and `--json` form

## Do not touch
- Agent crates (the CLI is a client only)
- App code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
