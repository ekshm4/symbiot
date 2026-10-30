# Section: 01-frontend/11-settings

**New in the rebuild.**

## Purpose
Settings screens that change how much Symbiot may do and what leaves the machine: execution profiles, storage and retention, route probing, and cloud sources. Every change here goes through ActionUI, and every setting that sends traffic out is off by default and labeled while on.

## Owns
- `app/src/features/settings/profiles/`
- `app/src/features/settings/storage/`
- `app/src/features/settings/routes/`
- `app/src/features/settings/cloud/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-017, D-032, D-045, D-047 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake `CacheService`)
- `mock-agent`

## Specs in this section (build order)
1. `execution-profiles-ui/` — Read only / Routine maintenance / Full control, custom copies with guard rails.
2. `storage-and-retention/` — Agent storage use and history limits; App local data sizes and clearing.
3. `route-probing-settings/` — The human-only switch for opt-in route probing (D-045, Proposed).
4. `cloud-integrations-settings/` — Add, test and remove read-only cloud audit sources (D-047, Proposed).

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `profiles.list / set_active / save / delete` | execution-profiles-ui |
| `storage.stats` | storage-and-retention |
| `config.get / config.set` | storage-and-retention, route-probing-settings |
| `routes.status` | route-probing-settings |
| `cloud.list_sources / test_source / enable_source / disable_source` | cloud-integrations-settings |

## Provides (services / exports for other sections)
- None

## Section budget
Each settings screen interactive < 300 ms; no setting applies without a confirmed plan.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] AI roles see every settings screen read-only (no switches, no save)
- [ ] No credential typed in `cloud-integrations-settings` is ever stored in `app.toml`, the cache, or logs (IPC and disk audit test)

## Do not touch
- Agent code
- Model settings (`05-ai-ui/model-settings-ui`)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
