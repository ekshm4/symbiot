# Product Spec: Redaction

**Section:** 03-agent/02-capture-core · **Spec:** redaction
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Remove secrets from every event, text and JSON value before it is stored, displayed or sent anywhere — implementing the shared `Redactor`.

## Problem
Captured command lines, headers, env output and logs routinely contain passwords and keys; storing them would make Symbiot the most valuable target on the machine.

## Goals
- Implements `Redactor`
- Detects credentials by field name, pattern and context
- Records what was redacted and why
- Fast enough for every event

## Non-goals
- Detecting secrets at rest in files (Secret Scan, 03-agent/06)
- Reversible encryption of secrets (values are dropped, never kept)

## Behavior
1. HTTP header fields named Authorization, Proxy-Authorization, Cookie, Set-Cookie, X-Api-Key, X-Auth-Token (case-insensitive) have values replaced by `••• redacted •••`.
2. Values matching built-in patterns are replaced: AWS access key ids and secrets, GitHub/GitLab tokens, Stripe live keys, Slack tokens, Google API keys, JWTs, PEM private key blocks, generic `password=`/`--password`/`-p<value>` in command lines.
3. Environment-style assignments whose name contains SECRET, TOKEN, PASSWORD, PASSWD, API_KEY, PRIVATE, or CREDENTIAL have their value redacted (prototype: `AWS_SECRET_ACCESS_KEY=••••`).
4. Each redaction appends `{field, reason}` to `symbiot.redactions`; the original value is never logged, stored or kept in memory after the call returns.
5. Users can add custom regex rules via config; invalid regex is rejected at config validation.
6. The redaction test corpus (≥ 200 samples) yields 100% redaction of labeled secrets and < 1% false positives on the clean corpus.
7. Redacting a 4 KB command line takes < 20 µs p99 on a laptop core.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
Under `[capture.redaction]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.redaction.custom_patterns` | [{name, regex, reason}] | `[]` | max 100, RE2 syntax |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Test corpora contain only synthetic, fake-format secrets. The crate has no logging of inputs.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
