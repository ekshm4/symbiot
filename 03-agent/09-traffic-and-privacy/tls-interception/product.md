# Product Spec: TLS Interception (opt-in per app)

**Section:** 03-agent/09-traffic-and-privacy · **Spec:** tls-interception
**Contracts:** module-interface@1.1.0, proxy-policy-format@1.0.0, event-schema@1.0.0
**Decisions:** D-028 (Proposed)

## Summary
For apps the user explicitly chooses, decrypt HTTPS locally using a Symbiot certificate authority generated on this machine, so headers can be inspected and policies applied.

## Problem
Most traffic is HTTPS; header policies and deep inspection are impossible without local decryption — but it's powerful and risky, so it must be explicit, per app, and fully removable.

## Goals
- Local CA generated on device
- Install/remove CA in system + user NSS stores
- Per-app and per-domain enable
- Automatic bypass for pinned apps
- Never on by default

## Non-goals
- Intercepting apps not explicitly enabled
- Exporting the CA key
- Client-certificate (mTLS) sites — always bypassed

## Behavior
1. Enabling interception for the first time generates an ECDSA P-256 CA valid 2 years with name "Symbiot Local CA (<hostname>)"; the private key is stored only in `/var/lib/symbiot/keys/` (0600).
2. The CA is added to the system trust store (`update-ca-certificates` or `update-ca-trust`) and to NSS databases of users in group `symbiot` (`~/.pki/nssdb`, Firefox profiles) — listed in the confirm dialog before it happens.
3. Interception applies only to enabled apps; per-domain bypass list defaults include banking-category domains bundled, OS update endpoints, and any domain the user adds.
4. If a TLS handshake with the client fails (certificate pinning), the domain is added to an automatic bypass list for that app and an FYI event explains it.
5. Upstream certificates are fully validated against the system store; invalid upstream certs cause the proxy to fail the connection (never downgrade trust).
6. Disabling interception (or uninstalling) removes the CA from every store it was added to and deletes the key.
7. Leaf certificates are cached in memory only (max 1,000, 24 h).

## Plain-language layer
- Confirm: "Turn on deep inspection for Chrome? Symbiot will create a private certificate that only exists on this machine and add it to: <list>. This lets Symbiot read Chrome's web headers locally. You can turn it off and remove the certificate anytime."
- "<domain> refuses inspection (it uses certificate pinning), so Symbiot lets it through untouched."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `traffic.enable_interception` | write | yes | human, remote_human |
| `traffic.disable_interception` | write | yes | human, remote_human |
| `traffic.bypass_domain` | write | yes | human, remote_human, operator |
| `traffic.ca_status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `web/info` | pinning bypass |
| `configuration/change` | CA installed/removed |

## Config
Under `[modules.traffic]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `interception.apps` | string[] | `[]` | — |
| `interception.bypass` | string[] | `(bundled defaults)` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Enabling interception is human-only (AI cannot turn on decryption). CA key never leaves the key directory; no tool returns it.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
