# Section: 01-frontend/04-action-confirm-ui

**Formerly:** `app/04-action-confirm-ui` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The human side of PLAN → CONFIRM → EXECUTE: shows every plan (from you, Copilot, Operator, rules or remote), makes each step's risk and reversibility obvious, collects confirmations, and lets anyone read the audit log. Implements `ActionUI` — the only place in the App that can confirm.

## Owns
- `app/src/features/actions/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-016, D-017, D-026, D-030 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` with fixture plan `docker_cleanup` and operator denial scenarios

## Specs in this section (build order)
1. `plan-view/` — Show a plan as numbered steps with state, destructive tags and requester (incl.
2. `confirm-dialogs/` — The moment of consent: a dialog that says what will happen, whether it can be undone, who asked, and — for AI-proposed steps — what data led to the proposal.
3. `audit-viewer/` — A read-only timeline of everything done on each machine — who, what, result — with filters and chain verification.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `actions.plan / actions.get / actions.subscribe` | plan-view |
| `actions.confirm / cancel / pause / resume / retry_step / skip_step` | plan-view |
| `actions.confirm` | confirm-dialogs |
| `tools.call (dry_run)` | confirm-dialogs |
| `audit.query` | audit-viewer |
| `audit.verify` | audit-viewer |

## Provides (services / exports for other sections)
- `ActionUI` service (plan-view)

## Section budget
Plan updates render within 100 ms of `actions.push`.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] The docker_cleanup plan renders like the prototype and completes with one confirmation
- [ ] No code path outside this section calls `AgentClient.confirm` (lint + test)
- [ ] Every destructive confirm requires a deliberate click (no Enter-to-confirm on destructive)

## Do not touch
- Executor logic (Agent)
- AI planning (`02-backend/02-ai-engine`)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
