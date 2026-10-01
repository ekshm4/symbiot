# Product Spec: Dependency Scan (project packages and supply chain)

**Section:** 03-agent/06-assessment-modules · **Spec:** dependency-scan
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** D-027 (Proposed), D-040 (Proposed)

## Summary
Check project dependencies (npm, pip, cargo) for known vulnerabilities, malicious packages and look-alike names, and check a package before it's installed.

## Problem
Most code on a developer machine is third-party; typosquatted and malicious packages are a growing attack path the OS-level scanner never sees.

## Goals
- Lockfile + installed-tree parsing
- OSV matching incl. malicious-package advisories
- Typosquat detection
- Pre-install check tool for confirm dialogs (D-027)

## Non-goals
- Rewriting lockfiles or upgrading packages
- Ecosystems beyond npm/PyPI/crates.io in v1

## Behavior
1. Supported inputs: `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`, `requirements*.txt` (pinned), `poetry.lock`, `Pipfile.lock`, `Cargo.lock`, plus installed `node_modules/*/package.json` and `site-packages/*.dist-info`.
2. Each dependency is matched against OSV data for its ecosystem; matches emit `vulnerability/info` with `package.type` set and the lockfile path.
3. OSV malicious-package entries (`MAL-` ids) emit `malware/info` tagged `malicious_package` → ACT NOW.
4. A dependency name within edit distance 1 (or separator/confusable variant) of a bundled top-5,000 package name for its ecosystem, but not equal, is tagged `typosquat:<target>` → WATCH.
5. `dependency_scan.check_package {ecosystem, name, version?}` returns known vulns, malicious flag and typosquat target in < 200 ms from local data (used before any install confirm).
6. Projects are discovered under the same roots as Secret Scan and in coding workspaces reported by the App; lockfile changes trigger re-scan within 60 s.

## Plain-language layer
- "The package '<name>' in <project> is known to be malicious. Remove it now."
- "'<name>' looks like the popular package '<target>' but isn't. Double-check before installing."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `dependency_scan.scan_project` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `dependency_scan.check_package` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `dependency_scan.list_findings` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `vulnerability/info` | vulnerable dependency |
| `malware/info` | malicious package |
| `package/info` | typosquat finding |

## Config
Under `[modules.dependency_scan]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `roots` | path[] | `(same as secret_scan)` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
