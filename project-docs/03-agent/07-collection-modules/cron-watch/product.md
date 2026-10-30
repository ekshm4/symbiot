# Product Spec: Cron Watch (scheduled tasks)

**Section:** 03-agent/07-collection-modules · **Spec:** cron-watch
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Watch cron tables and systemd timers, show exactly what changed, and record every scheduled run — so persistence tricks surface immediately.

## Problem
Attackers love cron for persistence (the prototype's `.sysupd` was a child of cron).

## Goals
- Parse crontabs and systemd timers
- Diff on change
- Record runs
- Suspicious-entry rules

## Non-goals
- Editing crontabs (removal is a Response tool via plans)
- at/batch jobs in v1

## Behavior
1. On start the module parses `/etc/crontab`, `/etc/cron.d/*`, `/var/spool/cron/crontabs/*` (and `/var/spool/cron/*`), `/etc/cron.{hourly,daily,weekly,monthly}/*`, and systemd timers with their services.
2. Changes to those paths (via File Watch interest) produce `configuration/change` with a line-level diff of entries.
3. Each run (process whose parent is cron/crond or a timer's service unit) emits `process/start` tagged `scheduled_run:<entry id>`.
4. Built-in rules: new entry executing from `/tmp`, `/dev/shm`, a hidden path, or piping downloads to a shell (`curl|sh`, `wget -O- |`) → ACT NOW; any new entry → FYI.
5. `cron_watch.list_entries {user?}` returns entries with schedule in plain words ("every day at 03:00").

## Plain-language layer
- "A new scheduled task runs a hidden program from /tmp every 5 minutes. This is a common way malware restarts itself."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `cron_watch.list_entries` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `cron_watch.get_history` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `configuration/change` | cron/timer changes |
| `process/start` | tagged scheduled runs |

## Config
Under `[modules.cron_watch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `include_timers` | bool | `true` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
