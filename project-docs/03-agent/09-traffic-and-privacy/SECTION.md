# Section: 03-agent/09-traffic-and-privacy

**Formerly:** `agent/09-traffic-and-privacy` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
See and control what apps send over the web: a local transparent proxy, optional TLS interception per app, deep traffic inspection (domain, method, status, headers — redacted), header policies (strip, rewrite, block) with preview and dry run, and forced DNS-over-HTTPS.

## Owns
- `crates/modules/traffic/ (module id `traffic`, tools `traffic.*` and `privacy.*`)`
- `crates/symbiot-proxy/ (proxy engine library)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/proxy-policy-format.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-006, D-028 (Proposed), D-039 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md`
- Network-namespace harness with a local HTTPS test server and test client (`tools/netns-harness/`)
- Fixture `privacy_whatsapp`

## Specs in this section (build order)
1. `local-proxy/` — Route chosen apps' web traffic through a local proxy transparently (no app settings), passing TLS through untouched unless interception is enabled for that app.
2. `tls-interception/` — For apps the user explicitly chooses, decrypt HTTPS locally using a Symbiot certificate authority generated on this machine, so headers can be inspected and policies applied.
3. `traffic-inspection/` — Record every request from watched apps — domain, IP, method, size, status, TLS version and redacted headers — and provide the request detail the Traffic view shows.
4. `header-policies/` — Apply per-app privacy policies that strip, rewrite or block headers and requests, with a before/after preview and a dry-run mode — drafted by anyone, enabled only by the user.
5. `doh-enforcement/` — Optionally send DNS lookups from chosen apps (or the whole machine) through an encrypted DNS-over-HTTPS resolver, while still seeing every lookup locally.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `traffic.enable_app` | write | local-proxy |
| `traffic.disable_app` | write | local-proxy |
| `traffic.list_apps` | read | local-proxy |
| `traffic.enable_interception` | write | tls-interception |
| `traffic.disable_interception` | write | tls-interception |
| `traffic.bypass_domain` | write | tls-interception |
| `traffic.ca_status` | read | tls-interception |
| `traffic.list_requests` | read | traffic-inspection |
| `traffic.get_request` | read | traffic-inspection |
| `privacy.list_policies` | read | header-policies |
| `privacy.save_policy` | write | header-policies |
| `privacy.set_policy_enabled` | write | header-policies |
| `privacy.set_policy_mode` | write | header-policies |
| `privacy.preview_policy` | read | header-policies |
| `privacy.delete_policy` | write | header-policies |
| `privacy.set_doh` | write | doh-enforcement |
| `privacy.doh_status` | read | doh-enforcement |

## Section budget
Off by default: zero cost. When enabled for an app: added latency p50 < 2 ms, p99 < 15 ms per request; proxy RSS < 60 MB; CPU < 3% of one core at 200 req/s.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] With every feature disabled, no nftables rules or listeners exist
- [ ] Disabling TLS interception removes the Symbiot CA from every trust store it was added to
- [ ] The WhatsApp fixture preview matches the prototype's BEFORE/AFTER exactly

## Do not touch
- Response/Kill Switch nftables tables
- Browser settings beyond trust-store CA install/remove

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
