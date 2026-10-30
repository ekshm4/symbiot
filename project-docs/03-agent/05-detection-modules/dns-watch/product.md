# Product Spec: DNS Watch

**Section:** 03-agent/05-detection-modules · **Spec:** dns-watch
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Spot dangerous domains in DNS lookups: machine-generated (DGA) names, look-alike (typosquat) domains, brand-new domains for a program, and regular 'beaconing' patterns.

## Problem
Malware finds its controller through DNS and phishing uses look-alike domains; catching the lookup warns before any connection completes.

## Goals
- DGA scoring
- Typosquat/homoglyph detection
- Beaconing detection
- Allowlist
- Explain tool

## Non-goals
- Blocking domains (Response/DoH policies)
- Online domain reputation lookups

## Behavior
1. Each `dns/protocol` event's registrable name (eTLD+1, via the public suffix list bundled) gets a DGA score from 0 to 1 combining character entropy, consonant-run length, digit ratio and a bundled character-bigram model; score ≥ 0.85 emits `dns/info` tagged `dga`.
2. A domain within edit distance ≤ 2 (or a homoglyph/punycode confusable) of a bundled top-10k domain list or a domain the user visited ≥ 20 times, but not equal to it, emits `dns/info` tagged `typosquat:<target>`.
3. ≥ 50 NXDOMAIN responses for distinct names from one process in 5 min emits `dns/info` tagged `nxdomain_storm`.
4. Queries from one process to the same domain at intervals with coefficient of variation < 0.1 over ≥ 10 occurrences emit `dns/info` tagged `beaconing`.
5. Domains on the `dns_allow` lookup list (and well-known CDN/OS update domains bundled) are never tagged.
6. `dns_watch.explain_domain` returns the score components and matched targets for a domain.
7. False-positive rate on the `quiet_day` fixture is 0 alerts at WATCH or higher.

## Plain-language layer
- "<Program> looked up a web address that looks randomly generated. Malware often does this to find its controller."
- "<domain> looks like <target> but isn't. It could be a phishing site."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `dns_watch.list_recent` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `dns_watch.explain_domain` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `dns_watch.allow_domain` | write | yes | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `dns/info` | dga, typosquat, nxdomain_storm, beaconing findings |

## Config
Under `[modules.dns_watch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `dga_threshold` | float | `0.85` | 0.5–0.99 |
| `typosquat.max_distance` | int | `2` | 1–3 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
