# Product Spec: Log Stream

**Section:** 03-agent/07-collection-modules · **Spec:** log-stream
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Read journald, syslog files and chosen application logs live, parse known formats into fields, and turn them into events — e.g. SSH logins and sudo use.

## Problem
Authentication, service and application activity only exists in logs.

## Goals
- journald reader
- File tailing with rotation handling
- Multiline support
- Symbiot decoders for common formats
- Authentication events

## Non-goals
- Windows Event Channel
- Remote syslog receiving from other devices (agentless monitoring is out of scope)
- Full-text log search engine

## Behavior
1. The module reads the systemd journal from the last saved cursor (or now on first start) and emits `log/info` events with `log.source: journald`, unit, priority and message (redacted).
2. Configured files are tailed; rotation (rename + new file) and truncation are detected and no lines are lost or duplicated.
3. Multiline entries (e.g. stack traces) are joined using a per-file start-pattern regex.
4. Symbiot decoders (YAML: match regex → field mapping) ship for: sshd (accepted/failed password/publickey, invalid user), sudo (command, failure), su, pam_unix, kernel (OOM, segfault), UFW/nftables log lines, nginx/apache access; decoded auth lines become `authentication/start` or `authentication/info` with `user.name`, `source.ip`, outcome.
5. Built-in rules: ≥ 10 failed SSH logins from one IP in 2 min → WATCH (suggest `response.block_ip`); successful SSH login after ≥ 10 failures from same IP → ACT NOW; sudo failure burst → WATCH.
6. Lines longer than 16 KB are truncated and tagged.
7. Per-source rate limit (default 1,000 lines/s); excess lines are counted and summarized every 10 s.

## Plain-language layer
- "Someone tried 57 passwords on your SSH server from 185.x.x.x in 2 minutes. [Block this address]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `log_stream.list_sources` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `log_stream.add_file` | write | yes | human, remote_human, operator |
| `log_stream.remove_file` | write | yes | human, remote_human, operator |
| `log_stream.test_decoder` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `log/info` | every collected line |
| `authentication/start|info` | decoded auth lines |

## Config
Under `[modules.log_stream]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `journald.enabled` | bool | `true` | — |
| `files` | [{path, multiline_start?}] | `[]` | max 200 |
| `rate_limit_lps` | int | `1000` | 10–100000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
