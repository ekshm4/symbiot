# Product Spec: Config System

**Section:** 03-agent/01-runtime · **Spec:** config-system
**Contracts:** agent-internal-interfaces@1.0.0, module-interface@1.1.0, config-schema@1.0.0
**Decisions:** —

## Summary
Load, validate, change and watch `symbiotd.toml`, giving every module its own validated section and auditing every change.

## Problem
Many independent modules need configuration; a bad value in one must not break others, and changes from the App or AI must be safe and recorded.

## Goals
- Implements `ConfigService`
- Per-module JSON Schema validation
- Atomic writes
- Live reconfigure
- Audited changes

## Non-goals
- App-side settings (`app.toml` is App-owned)
- Remote config management across Agents

## Behavior
1. Config is read from `/etc/symbiot/symbiotd.toml` (override with `--config`); a missing file means all defaults.
2. Each `[modules.<id>]` table is validated against that module's `config_schema`; an invalid table fails only that module with the validation message.
3. Unknown top-level keys produce one warning each at startup and are otherwise ignored.
4. `config.set` writes to a temp file, fsyncs and renames atomically; a crash mid-write leaves the previous file intact.
5. After a successful `config.set`, watchers of that section receive the new value and the owning module's `reconfigure` is called; if it returns an error the change is kept on disk and the module is restarted.
6. Every change writes an audit record with actor, section, redacted before and after values.
7. `config.get` returns the effective config (file + defaults) for a section, with secret-typed fields shown as `"<set>"`.

## Plain-language layer
- "Setting saved. <Module> restarted to apply it."
- "That value isn't valid for <setting>: <reason>."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `config.get` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `config.set` | write | yes (previous value kept in audit) | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `configuration/change` | each applied change |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
`config.set` on sections `remote`, `kill_switch.operator_auto_trigger`, `actions` and `network` is refused for AI actors (operator-permissions §2).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
