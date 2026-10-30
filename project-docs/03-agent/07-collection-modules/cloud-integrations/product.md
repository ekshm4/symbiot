# Product Spec: Cloud Integrations (opt-in)

**Section:** 03-agent/07-collection-modules · **Spec:** cloud-integrations
**Contracts:** module-interface@1.1.0, agent-internal-interfaces@1.0.0, event-schema@1.1.0, tool-schema@1.0.0, config-schema@1.0.0
**Decisions:** D-047 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Optionally pull security-relevant activity from the user's own cloud accounts — AWS CloudTrail, Azure Activity Log, Google Cloud Audit Logs, Microsoft 365 audit and GitHub audit log — into this Agent's event stream. Off by default, clearly labeled as network traffic, credentials kept encrypted on the Agent.

## Problem
Wazuh collects cloud audit logs. A developer with a VPS and a cloud account wants one place to see "someone turned off MFA". Doing it must not break P1: nothing goes out unless the person turns it on, and it must be visible while on.

## Goals
- Opt-in per source, human-enabled
- Read-only credentials, stored encrypted
- Normalize to event-schema `cloud.*`
- Built-in high-signal rules
- Visible outbound labeling

## Non-goals
- Writing to cloud accounts
- Organisation-wide multi-account fleet views
- Credentials in config files

## Behavior
1. No source is enabled on a fresh install and the module makes no network request until a person enables a source.
2. `cloud.enable_source {kind, name, credential}` stores the credential in the Agent's encrypted key store and, where the provider offers a permission check, rejects credentials that can write.
3. Each enabled source is polled every `interval_min` over HTTPS; polls are tagged `symbiot_self`, and `system.status` reports `cloud_sources: <n>` so the App shows an amber "CLOUD SOURCES ON" badge.
4. Records become events with `event.category: cloud`, `cloud.provider`, `cloud.account.id`, `cloud.service.name`, `event.action`, `user.name` and `source.ip`, redacted before storage.
5. Built-in rules alert on: root/owner console login (WATCH), MFA disabled for a user (ACT NOW), new access key created (WATCH), storage bucket made public (ACT NOW), audit logging turned off (ACT NOW).
6. A failing source (authentication error, rate limit) sets module health `Degraded` naming the source, and is never retried faster than its interval.
7. `cloud.disable_source {name}` stops polling immediately and deletes the stored credential.

## Plain-language layer
- "Cloud sources send requests from this machine to <provider> every 15 minutes to read your account's audit log."
- "MFA was turned off for <user> in your AWS account. If this wasn't you, turn it back on now."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `cloud.list_sources` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `cloud.test_source` | read | — | human, remote_human |
| `cloud.enable_source` | write | yes | human, remote_human |
| `cloud.disable_source` | write | yes | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `cloud/info` | each normalized audit record |
| `agent/error` | a source fails |

## Config
Under `[modules.cloud]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `sources` | [{kind, name, interval_min}] | `[]` | max 20 |
| `default_interval_min` | int | `15` | 5–1440 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Human-only enable (AI actors cannot add sources). Credentials are encrypted at rest, never returned by any tool, never logged. Outbound traffic is labeled and paused by the Kill Switch unless allowlisted. Follows P1, P2, P6, P12.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
