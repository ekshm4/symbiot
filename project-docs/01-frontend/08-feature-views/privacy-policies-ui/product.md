# Product Spec: Privacy Policies View

**Section:** 01-frontend/08-feature-views · **Spec:** privacy-policies-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
The PRIVACY CONTROL LAYER: per-app policies with strip/rewrite/block rules, before/after rewrite preview, dry run, and a switch only you can flip.

## Problem
Prototype privacy screen with WhatsApp, Chrome and System telemetry policies.

## Goals
- Policy list with mode
- Rule editor
- Rewrite preview
- Dry run / apply
- Deep-inspection notice

## Non-goals
- Traffic table (traffic-inspector-ui)

## Behavior
1. Policies list shows app, mode text and rules (e.g. "strip X-Forwarded-For", "rewrite User-Agent → generic").
2. "+ NEW POLICY — match by app / domain, then add strip · rewrite · block rules" opens an editor producing proxy-policy-format YAML.
3. REWRITE PREVIEW shows OUTGOING REQUEST — BEFORE and AFTER using `privacy.preview_policy`, marking stripped/rewritten/blocked lines.
4. DRY RUN sets mode dry_run; APPLY POLICY enables it — both via ActionUI.
5. Copilot "Draft a policy" fills the editor but saves disabled.
6. Policies needing deep inspection show the notice and a "Turn on deep inspection" button that opens `deep-inspection-consent` for that app (changed in the rebuild: the consent screen is the only place interception can be enabled).
7. A custom policy can be deleted (`privacy.delete_policy` through ActionUI); built-in example policies cannot be deleted, only left disabled.

## Plain-language layer
- "policies run in the local capture proxy · the copilot can draft a policy but never enables one — you flip the switch."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `privacy.list_policies / preview_policy` | read |
| `privacy.save_policy / set_policy_enabled / set_policy_mode` | via ActionUI |
| `traffic.enable_interception` | not called here any more — opened through `deep-inspection-consent` |
| `privacy.delete_policy` | via ActionUI (added in the rebuild) |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | changes |
| `AiService` | draft('policy') |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `Toggle`, `KeyValueList`, `Button`
- States to design: no policies, dry run, enforced, needs interception, invalid
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
