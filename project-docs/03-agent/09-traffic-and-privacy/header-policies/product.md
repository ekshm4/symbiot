# Product Spec: Header Policies

**Section:** 03-agent/09-traffic-and-privacy · **Spec:** header-policies
**Contracts:** module-interface@1.1.0, proxy-policy-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Apply per-app privacy policies that strip, rewrite or block headers and requests, with a before/after preview and a dry-run mode — drafted by anyone, enabled only by the user.

## Problem
Apps leak identity and telemetry through headers (User-Agent, X-Forwarded-For, Referer, Client-ID). The prototype's Privacy Control Layer lets users fix that.

## Goals
- Load policies in proxy-policy-format
- Enforce and dry-run modes
- Preview tool
- Built-in disabled examples (WhatsApp, Chrome, System telemetry)

## Non-goals
- Body rewriting
- Policies for non-intercepted HTTPS (they need interception, D-028)

## Behavior
1. Policies load from `/etc/symbiot/policies.d/*.yml`; invalid policies are disabled with an error visible in `privacy.list_policies`.
2. For a matching request, rules apply in file order; each applied rule is recorded in the event's `symbiot.policy.effect` and tags.
3. In `dry_run` mode, the event records what would change and the request is forwarded unmodified.
4. `privacy.preview_policy {policy, sample}` returns BEFORE and AFTER header lists with each line marked `kept|stripped|rewritten|blocked` (the prototype WhatsApp sample reproduces exactly).
5. Policies saved by AI actors are stored with `enabled: false`; enabling requires a human.
6. A policy targeting an HTTPS app without interception enabled is accepted but reported as `inactive: needs deep inspection`.
7. Built-in example policies ship disabled.

## Plain-language layer
- "policies run in the local capture proxy · the copilot can draft a policy but never enables one — you flip the switch."
- "This policy needs deep inspection for WhatsApp to work. [Turn on deep inspection]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `privacy.list_policies` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `privacy.save_policy` | write | yes | human, remote_human, operator |
| `privacy.set_policy_enabled` | write | yes | human, remote_human |
| `privacy.set_policy_mode` | write | yes | human, remote_human |
| `privacy.preview_policy` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `privacy.delete_policy` | write | yes (kept in audit) | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `web/change` | request modified by policy |
| `web/denied` | request blocked |

## Config
Under `[modules.traffic]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `policies_dir` | path | `/etc/symbiot/policies.d` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
