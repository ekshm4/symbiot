# Tech Spec: Packaging

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Reuses 03-agent/13 packaging; adds App packaging and a distro test matrix.

## Target layout
- `integration/packaging/app/` — tauri bundle configs, Flatpak manifest
- `ci/release.yml` — matrix build + sign
- `integration/tests/packaging/` — install/uninstall residue checks per distro
- `integration/justfile` — release automation

## Proposed changes
### 1. App bundling
Tauri bundler + Flatpak.

### 2. Signing
minisign/GPG, documented.

### 3. Distro matrix
VM per distro.

### 4. Release automation
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `builds_all_targets` | unit |
| 2 | `install_matrix` | integration-root |
| 3 | `clean_uninstall_matrix` | integration-root |
| 4 | `version_alignment` | unit |
| 5 | `signed_artifacts` | unit |
| 6 | `one_command_release` | unit |

## Rollout / migration
None — new code, no existing data or users.
