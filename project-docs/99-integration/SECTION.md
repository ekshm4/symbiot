# Section: 99-integration

## Purpose
The only section allowed to wire the real parts together: register every real Agent module and App feature module, run the two products against each other end to end, prove the whole prototype works on real machines, and package and release Symbiot.

## Owns
- `integration/ (compose scripts, e2e harness, release tooling)`
- `crates/symbiotd/src/registry.rs (the ONE line-per-module registry — the only shared file this section edits)`
- `app/src/shell/registry.ts (the App FeatureModule registry)`
- `ci/ (pipelines)`
- `RELEASE.md, CHANGELOG.md`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/alert-schema.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-005, D-015, D-023, D-028, D-039 (Proposed); all sections must be Accepted-ready

## Mocks used for standalone testing
- None for its own logic — integration replaces mocks with the real Agent and App. It still uses `tools/fixtures/` scenarios to drive end-to-end tests.

## Specs in this section (build order)
1. `agent-app-wiring/` — Assemble the real Agent from all its sections and the real App from all its feature modules, and confirm they speak the contracts to each other.
2. `end-to-end-tests/` — Automate the whole prototype story against real components, so the shipped product does everything the standalone demo showed — and the safety rules hold under real conditions.
3. `multi-agent-tests/` — Prove the prototype's fleet-of-one-cockpit works: one App connected to this machine, a Raspberry Pi and several VPS at once, with pairing, projects and aggregation.
4. `packaging/` — Build and ship both products: the Agent as .deb/.rpm/PKGBUILD with hardened systemd units, and the App as AppImage/.deb/.rpm/Flatpak — installable and cleanly removable on every supported distro.
5. `release-checklist/` — The human gate before a release: decisions accepted, safety verified, docs and licenses in order, and a short manual pass for the things automation can't judge (visual polish, plain-language quality).

## Tools exposed
None.

## Section budget
Whole system on a mid laptop under normal use: Agent < 2% of one core average and < 120 MB RSS with all default modules on; App < 300 MB RSS; end-to-end alert latency (event → alert visible in App) p95 < 1 s.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Every Agent module and App feature module is registered and starts
- [ ] The full prototype walkthrough passes as an automated e2e test on real components
- [ ] Clean install → use → uninstall on every supported distro leaves nothing behind
- [ ] The whole-system performance budget is met in CI

## Do not touch
- The internals of any section (integration wires and tests; it does not reimplement). A failing section is returned to its owner, not patched here beyond the two registry files.

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
