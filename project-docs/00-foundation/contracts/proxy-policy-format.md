# Contract: Proxy Policy Format

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/09 traffic-and-privacy, 01-frontend/08 privacy-policies-ui, AI layer (drafts)

Policies run in the Agent's local capture proxy. Header rewriting on HTTPS
requires TLS interception, which is off by default (D-028).

## 1. Policy

```yaml
id: POL-0001
version: 1
name: WhatsApp
enabled: false            # AI-drafted policies are always saved disabled
mode: enforce | dry_run
match:
  app: { process_name: [whatsapp, WhatsApp] }        # optional
  domains: ["*.whatsapp.net", "*.whatsapp.com"]       # optional; at least one of app/domains
rules:
  - { on: request,  action: strip,   header: X-Forwarded-For }
  - { on: request,  action: rewrite, header: User-Agent, value: "Mozilla/5.0 (generic)" }
  - { on: response, action: block_header, header: Set-Cookie, when: { contains: "presence=" } }
  - { on: request,  action: block_request, when: { method: POST, path_regex: "telemetry" } }
dns:
  force_doh: false
  resolver: "https://1.1.1.1/dns-query"               # used when force_doh
created_by: { type: human, id: "app:ek-laptop" }
```

Actions: `strip` · `rewrite` · `add` · `block_header` · `block_request` ·
`null_value`.

## 2. Built-in examples (disabled, from the prototype)

| Policy | Rules |
|--------|-------|
| WhatsApp | strip `X-Forwarded-For`; rewrite `User-Agent` → generic |
| Chrome | strip `Referer` cross-site; force DoH resolver |
| System telemetry | block `*.telemetry.*` POSTs; null `Client-ID` header |

## 3. Preview and dry run

- `privacy.preview_policy` returns BEFORE/AFTER for a sample request:
  each header marked `kept | stripped | rewritten | blocked`.
- `dry_run` mode logs `web` events with `symbiot.policy.effect` but changes
  nothing on the wire.

## 4. Rules

1. Enabling a policy is a `policy_change` action (confirm).
2. Copilot may draft; it never enables (prototype: "you flip the switch").
3. Policies that need TLS interception for a domain show a notice and
   require interception to be enabled for that app first.
