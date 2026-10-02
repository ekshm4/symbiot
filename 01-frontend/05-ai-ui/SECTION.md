# Section: 01-frontend/05-ai-ui

**Formerly:** part of `app/05-ai-layer` (split in the rebuild; the AI engine moved to `02-backend/02-ai-engine`). The pre-split brief is kept in `00-foundation/archive/05-ai-layer-SECTION-before-split.md`.

## Purpose
The screens for Symbiot's AI: add, test and remove models, choose which model does which job, set cloud permissions, and watch everything every AI role is doing — understandable for non-coders.

## Owns
- `app/src/features/ai/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/llm-provider-interface.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-012, D-013, D-022, D-042 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-llm.md` (local + cloud flagged instances)
- `app/src/testkit` (fake `AiService`)

## Specs in this section (build order)
1. `model-settings-ui/` — Add, test and remove models; choose which model handles which job; set cloud permissions — understandable for non-coders.
2. `ai-activity-view/` — A live list of what every AI role is doing and has done: role, model, local/cloud, tools used, plans proposed, and results.
3. `assistant-panel/` — One AI assistant reachable from every screen (Ask, Ctrl J, Ctrl K questions, "Ask about this"), with context attached, App-rendered evidence and plan cards that only open Plan View.

## Agent tools called
None directly — both views use `AiService` (from `02-backend/02-ai-engine`).

## Provides (services / exports for other sections)
- None

## Section budget
Activity list stays smooth with 1,000 entries (virtualized); settings changes apply without restart.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] With no model configured, both views show the empty state and no errors are logged
- [ ] Every cloud model entry carries the CLOUD label wherever it appears

## Do not touch
- Provider adapters, router, privacy guard, runtime loop (`02-backend/02-ai-engine`)
- Confirmation (`01-frontend/04-action-confirm-ui` only)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
