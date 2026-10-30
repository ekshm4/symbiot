# Product Spec: Secret Scan (exposed credentials)

**Section:** 03-agent/06-assessment-modules · **Spec:** secret-scan
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Find passwords, API keys and private keys that are exposed: in files, in `.env` files, in git history, readable by other users, or pushed to remotes.

## Problem
Developers leak keys constantly — a committed Stripe key or world-readable SSH key is often the whole breach.

## Goals
- File content scanning with our own detector set
- Permission exposure checks
- Git history scanning
- Live re-scan on file changes
- Fingerprints only, never values

## Non-goals
- Rotating keys
- Contacting providers
- Scanning other users' homes unless configured

## Behavior
1. Detectors (written by us) cover: AWS keys, GCP service account JSON, Azure connection strings, GitHub/GitLab tokens, Stripe keys, Slack tokens, OpenAI/Anthropic-style API keys, JWTs, PEM/OpenSSH private keys, `.env` assignments of secret-named variables, and generic high-entropy strings next to secret keywords.
2. Each finding emits `secret/info` with `secret.type`, `secret.location` (path and line), `secret.fingerprint` (SHA-256 of the value) and `secret.exposure`; the value is never stored, emitted or logged.
3. Private keys with mode wider than 0600, and cloud credential files readable by group/other, get exposure `world_readable`.
4. In git repositories, `secret_scan.scan_repo` walks history (all branches, max 10,000 commits by default) and reports exposure `committed` with commit id; if a remote URL exists, tag `has_remote`.
5. The same fingerprint found in multiple places yields one alert with all locations as evidence.
6. Scan roots default to the home directories of users in group `symbiot`, excluding caches, `node_modules`, `.venv`, `target`, browser profiles; files > 5 MB and binaries are skipped.
7. Files changed under scan roots are re-scanned within 60 s (via File Watch interest with `recursive: true`, debounced).
8. A user can mark a finding as `test_fixture` or `revoked`; it's suppressed by fingerprint.

## Plain-language layer
- "Your AWS secret key is saved in plain text in <file> and was committed to git. Anyone with the repo can use it. Revoke it in your AWS console, then remove it. [Explain]"
- "Your private SSH key can be read by other users on this machine. [Fix permissions]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `secret_scan.scan_path` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `secret_scan.scan_repo` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `secret_scan.list_findings` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `secret_scan.suppress` | write | yes | human, remote_human |
| `secret_scan.fix_permissions` | write | yes (previous mode recorded) | human, remote_human, operator |
| `secret_scan.install_git_hook` | write | yes | human, remote_human, operator, coding_agent |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `secret/info` | exposed secret finding |

## Config
Under `[modules.secret_scan]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `roots` | path[] | `(homes of symbiot group)` | — |
| `git.max_commits` | int | `10000` | 100–1000000 |
| `exclude` | glob[] | `(defaults above)` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Detector matching happens in memory; only fingerprints leave the function. Scanner never follows symlinks outside roots.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
