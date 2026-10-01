# Product Spec: Encrypted Storage

**Section:** 03-agent/01-runtime · **Spec:** encrypted-storage
**Contracts:** storage-api@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** D-032 (Proposed)

## Summary
Provide the encrypted database and blob store behind `storage-api.md`, with migrations, retention and safe behavior when the disk is full.

## Problem
Symbiot's own archive of traffic and process history is sensitive; if the disk is copied, it must be unreadable. It must also never corrupt or grow without bound.

## Goals
- SQLCipher database + encrypted blobs
- Key generation and protection
- Schema migrations
- Retention jobs
- Disk-full handling

## Non-goals
- TPM sealing (later)
- Deciding which tables pipeline/executor create beyond the logical stores (they own their schemas via migrations registered here)

## Behavior
1. On first start, a 256-bit random key is written to `/var/lib/symbiot/keys/storage.key` with mode 0600 owner root; the directory is 0700.
2. If the key file has permissions wider than 0600, the Agent refuses to open storage and reports `storage key permissions too open`.
3. The database file cannot be opened by SQLite without the key (verified by a test opening it with plain SQLite).
4. Each consuming section registers numbered migrations; migrations run once, in order, inside a transaction; a failed migration aborts startup with its number and error.
5. `ModuleStore` operations are confined to the calling module's namespace; accessing another namespace returns `NAMESPACE_FORBIDDEN`.
6. A retention job runs hourly and deletes events older than `storage.events_max_days` or oldest-first above `storage.events_max_gb`; audit records are never deleted before 90 days regardless of config.
7. When free space on the data volume drops below 2%, event writes stop, an `agent/error` event is emitted, and writes resume automatically above 5%.
8. After `kill -9` during heavy writes, the database opens cleanly (WAL mode) with no corruption.

## Plain-language layer
- Alert: "Symbiot's storage is almost full, so new events aren't being saved. Live monitoring still works. Free up space or lower the history limit."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `storage.stats` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/error` | disk full / storage error |
| `agent/change` | retention run summary |

## Config
Under `[storage]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `storage.events_max_days` | int | `30` | 1–3650 |
| `storage.events_max_gb` | float | `5` | 0.5–1000 |
| `storage.alerts_max_days` | int | `180` | 7–3650 |
| `storage.audit_max_days` | int | `365` | 90–3650 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Key never logged or emitted. Blobs are encrypted with XChaCha20-Poly1305 using a subkey derived from the storage key (HKDF, label `symbiot-blobs-v1`).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
