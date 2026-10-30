# Contract: Auth and Pairing

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/12, 03-agent/13, 02-backend/01-agent-connections, 01-frontend/02-connections-ui

## 1. Local

Membership in group `symbiot` = role `owner`. Installer adds the installing
user. No passwords.

## 2. Pairing a remote Agent (e.g. Pi, VPS)

1. On the Agent: `symbiot pair --role owner|viewer` (requires root). The
   Agent enables the remote listener if needed and prints:
   - a **pairing code**: 8 characters from an unambiguous alphabet, valid 10 min, single use
   - the Agent's address and certificate fingerprint (short form)
2. In the App: *Add machine* → enter address + code.
3. Exchange: App sends its self-signed client certificate + code over a TLS
   connection that pins the Agent fingerprint shown by the CLI; the Agent
   verifies the code, stores the App certificate with the chosen role, and
   returns confirmation.
4. Both sides store the other's certificate fingerprint. All later
   connections are mTLS with pinned certificates.
5. Wrong code 5 times → pairing locked for 15 minutes.

## 3. Roles

| Role | Can |
|------|-----|
| `owner` | everything its actor rules allow |
| `viewer` | `read` tools, queries, subscriptions only |

## 4. Revocation

- Agent: `symbiot clients list` / `symbiot clients revoke <id>` — takes
  effect immediately, drops live connections.
- App: *Remove machine* deletes its local keys.

## 5. Remote Operator (D-018, proposed)

AI actors (`operator`, `coding_agent`) over a remote connection are refused
unless enabled on that Agent: `symbiot remote-operator enable`.
Copilot (read-only) is allowed for `owner` and `viewer`.

## 6. Storage of keys

- Agent: `/var/lib/symbiot/keys/` (0600 root).
- App: OS keyring; `agents.toml` stores only address, name, fingerprint.
