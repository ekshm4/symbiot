# Product Spec: File Watch (file integrity)

**Section:** 03-agent/05-detection-modules · **Spec:** file-watch
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Watch important files and folders and report, live, when they are created, changed or deleted — with who did it, what changed and whether it matters.

## Problem
Attackers change system binaries, SSH keys, startup scripts and configs. Scanning on a timer finds this hours later; Symbiot should know in seconds.

## Goals
- Default protected path set
- User-added paths
- Hashes before/after
- Text diffs for small config files
- Optional baseline scan
- Built-in rules for high-risk changes

## Non-goals
- Windows registry
- Blocking writes
- Content malware scanning (Threat Scan)

## Behavior
1. On start, File Watch registers interests for the default set: `/etc`, `/usr/bin`, `/usr/sbin`, `/usr/lib/systemd`, `/etc/systemd`, `/boot`, `/root/.ssh`, `/home/*/.ssh`, `/home/*/.bashrc`, `/home/*/.profile`, `/home/*/.config/autostart`, `/etc/cron*`, `/var/spool/cron`.
2. For each change event on a watched path, File Watch emits `file/change` (or creation/deletion) with `file.hash.sha256` and `file.previous.hash.sha256` (from its baseline store), size, mode, owner and the acting process.
3. For text files ≤ 64 KB under `/etc` or user-added `diff: true` paths, `file.diff` holds a unified diff (redacted, ≤ 4 KB).
4. Changes whose content hash equals the previous hash (touch, rewrite-same) are emitted with tag `no_content_change` at `FYI` level only.
5. `file_watch.baseline_scan` hashes all watched files (throttled to 20 MB/s) to (re)build the baseline and reports counts of added/changed/missing files since the last baseline.
6. Changes made by package managers (dpkg, rpm, pacman, apt, dnf) are tagged `package_manager` and alert rules treat them as expected.
7. Built-in rules alert on: system binary replaced outside a package manager (ACT NOW), `authorized_keys` changed (WATCH), new autostart/systemd unit (WATCH), `/etc/passwd`/`/etc/shadow`/`/etc/sudoers*` changed (ACT NOW unless package manager).
8. `file_watch.add_path` / `remove_path` change the watch set at runtime; paths under `/proc`, `/sys`, `/dev` are rejected.
9. Burst changes (e.g. system upgrade) are coalesced by capture; File Watch hashes lazily with a queue cap of 10,000 files, then emits one `file/change` summary tagged `hash_backlog`.

## Plain-language layer
- "<Program> changed <file>." / "A system program was replaced outside of a normal update. This could mean malware replaced it. [Explain] [Show changes]"
- "Someone added a new SSH key that can log into this machine. If this wasn't you, remove it."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `file_watch.list_paths` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `file_watch.add_path` | write | yes | human, remote_human, operator |
| `file_watch.remove_path` | write | yes | human, remote_human, operator |
| `file_watch.get_changes` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `file_watch.baseline_scan` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `file_watch.get_diff` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `file/creation|change|deletion` | watched path changes |
| `finding (file/info)` | baseline scan differences |

## Config
Under `[modules.file_watch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `paths_extra` | [{path, recursive, diff}] | `[]` | max 500 |
| `hash_max_mb` | int | `256` | 1–4096 |
| `scan_throttle_mb_s` | int | `20` | 1–500 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
