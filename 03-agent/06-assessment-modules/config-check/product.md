# Product Spec: Config Check (security configuration assessment)

**Section:** 03-agent/06-assessment-modules · **Spec:** config-check
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Run hardening policies against the machine's settings and report each check as passed, failed or not applicable, with a plain explanation and the fix.

## Problem
Most breaches use weak settings (SSH passwords, no firewall, world-writable files). Users don't know which settings matter.

## Goals
- Symbiot policy format (YAML)
- Built-in 'Symbiot Linux Baseline' policy
- Scheduled + change-triggered runs
- Score and trend
- Remediation text (plain + technical)

## Non-goals
- Auto-fixing settings (fixes are proposed plans via other tools)
- Reproducing CIS benchmark text (clean-room)
- Windows/macOS

## Behavior
1. Policies are YAML files with `id, name, description, applies_to (distro/version conditions), checks[]`; each check has `id, title, why (plain), fix (plain), fix_technical, severity, condition` where condition types are: `file_exists`, `file_mode`, `file_contains` (RE2), `sysctl`, `service_state`, `package_installed`, `command_output` (from an allowlist of read-only commands), combined with all/any/not.
2. The built-in Symbiot Linux Baseline has ≥ 30 checks including: SSH root login disabled, SSH password auth disabled, firewall active, automatic security updates on, no world-writable files in `$PATH` dirs, `/tmp` noexec or sticky, core dumps restricted, unattended sudo NOPASSWD entries flagged, kernel ASLR on, ptrace scope ≥ 1.
3. A policy whose `applies_to` doesn't match the system is skipped with status `not_applicable`.
4. Each check result emits a `configuration/info` finding with `config.policy.id`, `config.check.id`, `config.check.result`, and remediation; only failures produce alerts (via built-in rule mapping severity).
5. Policies run daily and whenever File Watch reports a change to a file a check reads (debounced 60 s).
6. `config_check.get_score` returns passed/(passed+failed) per policy and the last 30 results.
7. `command_output` checks run only allowlisted binaries with fixed arguments, a 10 s timeout, and no shell.

## Plain-language layer
- "Your SSH server allows password logins. Attackers try millions of passwords. Fix: use keys and turn off passwords. [Show how]"
- Score: "Security setup: 24 of 31 checks passed"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `config_check.list_policies` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config_check.run_policy` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config_check.get_results` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config_check.get_score` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config_check.explain_check` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config_check.add_policy` | write | yes | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `configuration/info` | check result findings |

## Config
Under `[modules.config_check]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `schedule` | cron expr | `"R 3 * * *" (random minute, 03:xx)` | — |
| `policies_dir` | path | `/etc/symbiot/policies.d` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
