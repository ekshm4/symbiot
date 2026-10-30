# Product Spec: Privacy Guard

**Section:** 02-backend/02-ai-engine · **Spec:** privacy-guard
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Stop secrets and private data from reaching cloud models, label every AI message Local or Cloud, and keep an honest record of what went where.

## Problem
Cloud AI breaks 'nothing leaves this machine' unless it's controlled and visible (P1, P6).

## Goals
- Redaction before cloud calls
- Local/Cloud badges
- Per-request record
- Optional prompt audit

## Non-goals
- Anonymizing IPs/hostnames by default (user option only)

## Behavior
1. Before any cloud request, all message content passes a redactor with the same secret classes as the Agent plus user patterns; redactions are counted in the activity record.
2. Every AI message in the UI shows a ModelBadge with model name and LOCAL/CLOUD.
3. Setting `ai.cloud_mask_hosts` (default off) also replaces hostnames, usernames and private IPs with placeholders for cloud calls.
4. `ai.audit_prompts` (default off) stores full prompts locally for review; otherwise only metadata is recorded.
5. The status bar LocalBadge switches to amber while any cloud route is enabled.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ai.cloud_mask_hosts` | bool | `false` | — |
| `ai.audit_prompts` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `ModelBadge`, `LocalBadge`
- States to design: local, cloud
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
