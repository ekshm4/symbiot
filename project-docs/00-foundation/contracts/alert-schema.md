# Contract: Alert Schema

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/03 (producer), 03-agent/05–11 (producers via rules/ML), 01-frontend/03 (consumer), AI layer

An alert is a detection result that points at evidence events. Rules and ML
produce the **same** shape (D-029).

## 1. Fields

| Field | Type | Req | Notes |
|-------|------|-----|-------|
| `schema.version` | string | ✅ | `"1.0"` |
| `alert.id` | string | ✅ | ULID |
| `alert.created` | timestamp | ✅ | |
| `alert.updated` | timestamp | ✅ | |
| `alert.status` | enum | ✅ | `open` · `acknowledged` · `resolved` · `false_positive` · `suppressed` |
| `alert.severity` | int 1–5 | ✅ | 1 info · 2 low · 3 medium · 4 high · 5 critical |
| `alert.risk_label` | enum | ✅ | derived: 1→`FYI`, 2–3→`WATCH`, 4–5→`ACT NOW` |
| `alert.category` | enum | ✅ | `malware` · `exfiltration` · `c2` · `persistence` · `privilege` · `credential_exposure` · `vulnerability` · `misconfiguration` · `integrity` · `privacy` · `device` · `anomaly` · `policy` · `other` |
| `alert.confidence` | enum | ✅ | `low` · `medium` · `high` |
| `detector.type` | enum | ✅ | `rule` · `ml` · `module` |
| `detector.id` | string | ✅ | rule id, model version, or module id |
| `detector.version` | string | ✅ | |
| `ml.score` / `ml.threshold` | float | ml only | e.g. −0.62 / −0.50 |
| `summary.what` | string | ✅ | plain, ≤ 20 words |
| `summary.why` | string | ✅ | plain, ≤ 20 words |
| `summary.todo` | string | ✅ | plain, ≤ 20 words |
| `technical.title` | string | ✅ | precise technical one-liner |
| `technical.detail` | string | ❌ | longer technical explanation |
| `evidence.event_ids` | string[] | ✅ | ≥ 1, max 100 |
| `evidence.primary` | object | ✅ | copy of the single most relevant event |
| `entities` | object | ❌ | quick refs: `process.pid`, `process.name`, `destination.ip`, `file.path`, `user.name`, `device.serial` |
| `mitre.tactics` | string[] | ❌ | e.g. `TA0011` |
| `mitre.techniques` | string[] | ❌ | e.g. `T1071` |
| `suggested_actions` | object[] | ❌ | `[{ "tool": "response.block_ip", "args": {...}, "label": "Block it" }]` — proposals only |
| `group.key` | string | ❌ | dedupe key; repeated matches update `group.count` instead of new alerts |
| `group.count` | int | ❌ | |
| `resolution.by` | actor | ❌ | who closed it |
| `resolution.note` | string | ❌ | |
| `agent.id` | string | ✅ | |

## 2. Rules

1. `summary.*` follow `plain-language-guide.md`. They are produced from
   templates in the rule (or module), filled with entity names — never by an
   LLM inside the Agent (D-022).
2. `suggested_actions` never execute by themselves (D-017). The App turns
   them into plans via `actions.plan`.
3. Dedup: an alert with an existing open `group.key` increments
   `group.count`, updates `alert.updated` and appends evidence (up to cap).
4. Status transitions: `open → acknowledged → resolved`;
   any → `false_positive` (human only); any → `suppressed` (by rule
   suppression, human-created).
5. Marking `false_positive` also writes training label `normal` on the
   primary event if ML produced the alert (feeds 03-agent/11).

## 3. Example

```json
{
  "schema": {"version": "1.0"},
  "alert": {"id": "01J2Z7QA…", "created": "2026-07-09T19:59:03.6Z",
            "updated": "2026-07-09T19:59:03.6Z", "status": "open",
            "severity": 4, "risk_label": "ACT NOW", "category": "exfiltration",
            "confidence": "medium"},
  "detector": {"type": "ml", "id": "isolation_forest", "version": "v3"},
  "ml": {"score": -0.62, "threshold": -0.50},
  "summary": {
    "what": "A hidden program started by cron is sending data to a server in Bulgaria.",
    "why": "This could be someone taking data from your machine.",
    "todo": "Block the connection, then isolate the program."},
  "technical": {"title": "Outbound tcp/4242 → 91.207.4.18 from unsigned /tmp/.sysupd (child of cron)"},
  "evidence": {"event_ids": ["01J2Z7Q9M3K8X4R2T6V0B5N1CH"], "primary": {"…": "event"}},
  "entities": {"process": {"pid": 3990, "name": ".sysupd"}, "destination": {"ip": "91.207.4.18"}},
  "mitre": {"tactics": ["TA0010"], "techniques": ["T1041"]},
  "suggested_actions": [
    {"tool": "response.block_ip", "args": {"ip": "91.207.4.18"}, "label": "Block it"},
    {"tool": "quarantine.isolate_process", "args": {"pid": 3990}, "label": "Isolate program"}],
  "agent": {"id": "7c0e…"}
}
```
