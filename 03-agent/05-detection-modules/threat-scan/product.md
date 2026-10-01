# Product Spec: Threat Scan (malware and rootkits)

**Section:** 03-agent/05-detection-modules · **Spec:** threat-scan
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** D-034 (Proposed)

## Summary
Check programs when they start and files on request against malware signatures and known-bad hashes, and run rootkit behavior checks.

## Problem
Signature-based detection is still the fastest way to name known malware, and rootkits hide in ways only cross-checks reveal.

## Goals
- Exec-time hash check
- Optional YARA scanning (yara-x)
- Optional ClamAV via clamd socket
- Rootkit checks
- On-demand scans

## Non-goals
- Bundling a commercial signature set (the user supplies YARA rules or ClamAV DB; we ship a small starter set written by us)
- Cloud reputation lookups by default (D-034)

## Behavior
1. On every `process/start` with a new executable hash, the hash is checked against Threat Intel hash lists; a hit emits `malware/info` with the list name.
2. If YARA is enabled, executables ≤ 50 MB are scanned on first sight (per inode+mtime) in a worker pool; a match emits `malware/info` with rule name and namespace.
3. If ClamAV is enabled and `clamd` is reachable on its local socket, files can be scanned via `threat_scan.scan_path`; unreachable clamd sets module health `Degraded` with the reason.
4. `threat_scan.run_rootkit_check` performs: PIDs visible to eBPF but hidden from /proc; listening ports seen in eBPF but hidden from /proc/net; kernel modules loaded but not listed in /proc/modules via sysfs cross-check; hidden files/dirs in `/dev`; setuid binaries outside package-owned paths. Each finding emits `malware/info` tagged `rootkit:<check>`.
5. The rootkit check runs daily at a random minute and on demand; it finishes in < 60 s on a laptop.
6. Built-in rules: hash/IOC hit → ACT NOW; YARA match → ACT NOW (confidence from rule meta); rootkit finding → ACT NOW; each suggests `quarantine.isolate_process` or `quarantine.quarantine_file`.
7. `threat_scan.add_yara_rules` validates and compiles a rules file before saving; invalid rules are rejected with the compiler error.

## Plain-language layer
- "<Program> matches known malware (<name>). Isolate it now. [Isolate] [Explain]"
- "Symbiot found a program hiding from the system's process list. This is typical of rootkits."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `threat_scan.scan_path` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `threat_scan.scan_process` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `threat_scan.run_rootkit_check` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `threat_scan.list_engines` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `threat_scan.add_yara_rules` | write | yes | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `malware/info` | hash hit, YARA match, clamd detection, rootkit finding |

## Config
Under `[modules.threat_scan]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `yara.enabled` | bool | `false` | — |
| `yara.rules_dir` | path | `/etc/symbiot/yara` | — |
| `clamav.enabled` | bool | `false` | — |
| `clamav.socket` | path | `/run/clamav/clamd.ctl` | — |
| `scan_max_mb` | int | `50` | 1–1024 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
