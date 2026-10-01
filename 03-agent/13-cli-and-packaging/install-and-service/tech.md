# Tech Spec: Install and Service

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`cargo-deb`, `cargo-generate-rpm`, PKGBUILD; maintainer scripts call `symbiot uninstall-cleanup` for the cleanup logic (tested in VMs).

## Target layout
- `packaging/deb/` — control, postinst, prerm, postrm
- `packaging/rpm/` — spec scriptlets
- `packaging/arch/PKGBUILD` — —
- `packaging/systemd/` — symbiotd.service, user/symbiot-mediad.service
- `crates/symbiot-cli/src/cmd/doctor.rs` — doctor
- `crates/symbiot-cli/src/cmd/cleanup.rs` — uninstall cleanup

## Proposed changes
### 1. Units
—

### 2. Packages + scripts
—

### 3. Doctor + cleanup
VM matrix tests.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `install_setup` | integration |
| 2 | `install_preflight` | integration |
| 3 | `unit_hardening` | unit |
| 4 | `clean_uninstall` | integration |
| 5 | `doctor_command` | unit |

## Rollout / migration
None — new code, no existing data or users.
