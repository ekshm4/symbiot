# Tech Spec: File Activity Capture

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
fanotify (FAN_REPORT_DFID_NAME, filesystem marks, kernel ≥ 5.9) for create/modify/delete/rename/attrib with pid in metadata; eBPF fentry on `security_file_open` only for `sensitive` read interests.

## Target layout
- `crates/symbiot-capture/src/file/fanotify.rs` — fanotify init, marks, event loop
- `crates/symbiot-capture/src/file/interest.rs` — interest trie and matching
- `crates/symbiot-capture/src/file/resolve.rs` — file handle → path resolution (open_by_handle_at)
- `crates/symbiot-capture-ebpf/src/file_open.rs` — sensitive-read program with path prefix map
- `crates/symbiot-capture/src/file/coalesce.rs` — burst coalescing

## Proposed changes
### 1. Fanotify backend
Filesystem marks per mount containing interests; userspace filtering by trie.

### 2. Path resolution
Directory FID + name → full path, cached.

### 3. Sensitive reads
BPF prefix map populated from interests.

### 4. Coalescing
Per-file 1 s window when directory rate exceeds threshold.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `interest_registration` | unit |
| 2 | `file_change_events` | integration-root |
| 3 | `rename_old_new` | unit |
| 4 | `sensitive_read_events` | integration-root |
| 5 | `burst_coalescing` | unit |
| 6 | `mount_changes_followed` | integration-root |
| — | `git_checkout_50k_files` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
