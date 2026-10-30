# Product Spec: Onboarding

**Section:** 01-frontend/03-user-layer · **Spec:** onboarding
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
A short first run: confirm Symbiot is protecting this machine, pick Simple or Pro, optionally add an AI model (or skip), and see the first safe checks — no configuration required.

## Problem
Non-coders must be protected with zero setup (P12) and understand what Symbiot does in under two minutes.

## Goals
- Local agent check
- Mode choice
- AI: add a model or skip (D-013)
- First scan summary
- Never blocks usage

## Non-goals
- Account creation (none exists)
- Remote machine setup (available later from the switcher)

## Behavior
1. Step 1 shows agent status: protecting / not installed (with install instructions) / permission fix.
2. Step 2 offers Simple (default) or Pro with one sentence each.
3. Step 3 offers "Add a model" (opens model settings) or "Skip for now"; skipping leaves every non-AI feature working.
4. Step 4 runs quick read-only checks (config score, secrets in home, open alerts) and shows a 3-line summary.
5. Onboarding can be skipped at any step and never shown again unless reset from settings; completion sets `onboarding.completed`.
6. The hero reads "See everything. Share nothing." with the subtitle from the prototype.

## Plain-language layer
- "See everything. Share nothing. — every event captured, labeled and learned — without leaving this machine."
- "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.status` | agent check |
| `config_check.get_score / secret_scan.list_findings / alerts.query` | first checks |

## Services used
| Service | Use |
|---|---|
| `SettingsStore` | mode, onboarding flag |
| `Navigator` | open model settings |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `onboarding.completed` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Button`, `Panel`, `EmptyState`
- States to design: agent missing, permission denied, checks loading, checks done
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
