# Contract: Rule Format

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/03 rules engine (evaluator), 03-agent/05–11 (ship built-in rules), 01-frontend/08 rules-ui (editor), AI layer (drafts rules)

One YAML format for detection rules and pre-label candidate rules (D-029).

## 1. File layout

- Built-in rules: shipped with the Agent, read-only, `/usr/share/symbiot/rules/*.yml`
- User rules: `/etc/symbiot/rules.d/*.yml`
- One file may hold many rules (`rules:` list).
- Rule IDs: built-in `SYM-<AREA>-<NNNN>` (e.g. `SYM-NET-0004`); user rules `USR-<NNNN>`.

## 2. Rule fields

| Field | Type | Req | Notes |
|-------|------|-----|-------|
| `id` | string | ✅ | unique |
| `version` | int | ✅ | bump on change |
| `name` | string | ✅ | short technical name, e.g. "Odd ports" |
| `description` | string | ✅ | plain-language, one sentence |
| `enabled` | bool | ✅ | |
| `mode` | enum | ✅ | `alert` · `label_candidate` |
| `match` | Condition | ✅ | see §3 |
| `correlate` | object | ❌ | see §4 |
| `output` | object | ✅ | see §5 |
| `suppress` | Condition[] | ❌ | exceptions |
| `tags` | string[] | ❌ | |
| `created_by` | actor | ✅ | AI-drafted rules keep the AI actor here |

## 3. Conditions

A condition is one of:

```yaml
all: [ <condition>, ... ]      # AND
any: [ <condition>, ... ]      # OR
not: <condition>
field: <dotted.path>           # leaf
op: eq | ne | in | not_in | contains | starts_with | ends_with | regex |
    gt | gte | lt | lte | cidr | exists | missing | in_list
value: <scalar | list>          # for in_list: name of a lookup list
```

- `regex` uses RE2 syntax (linear time; no backtracking).
- `cidr` matches IP fields against one or more CIDRs.
- `in_list` checks a named lookup list (IOC lists, allowlists) managed by
  enrichment (03-agent/03).
- String comparisons are case-sensitive unless `case_insensitive: true`.

## 4. Correlation (optional)

```yaml
correlate:
  group_by: [process.executable, destination.ip]
  window: 5m          # s, m, h
  count_gte: 20       # threshold within window
  distinct: dns.question.name   # optional: count distinct values instead
```

## 5. Output

```yaml
output:
  severity: 1-5
  category: <alert.category>
  confidence: low|medium|high
  summary:                      # templates; {{field.path}} placeholders
    what: "{{process.name}} is connecting to an unusual port on {{destination.ip}}."
    why:  "Malware often uses uncommon ports to hide."
    todo: "Check the program; block it if you don't recognize it."
  technical: "tcp/{{destination.port}} → {{destination.ip}} from {{process.executable}}"
  mitre: { tactics: [TA0011], techniques: [T1571] }
  suggested_actions:
    - tool: response.block_ip
      args: { ip: "{{destination.ip}}" }
      label: "Block it"
  group_key: "{{rule.id}}:{{process.executable}}:{{destination.ip}}"
  # label_candidate mode only:
  label: suspicious             # normal|suspicious|anomaly|exclude
```

Missing template fields render as `unknown` — never as blank.

## 6. Examples (from the prototype's Rules view)

```yaml
rules:
  - id: USR-0001
    version: 1
    name: Known git hosts
    description: Connections to well-known code hosts are normal.
    enabled: true
    mode: label_candidate
    match: { field: destination.domain, op: in_list, value: known_git_hosts }
    output: { severity: 1, category: other, confidence: high,
              summary: { what: "{{process.name}} talked to a known code host.", why: "This is normal.", todo: "Nothing to do." },
              technical: "network_dest ∈ known_git_hosts", label: normal }
    created_by: { type: human, id: "app:ek-laptop" }

  - id: USR-0002
    version: 1
    name: Odd ports
    description: Outbound connections to ports 4242 or 31337 are suspicious.
    enabled: true
    mode: alert
    match:
      all:
        - { field: network.direction, op: eq, value: outbound }
        - { field: destination.port, op: in, value: [4242, 31337] }
    output:
      severity: 4
      category: c2
      confidence: medium
      summary:
        what: "{{process.name}} is connecting to an unusual port on {{destination.ip}}."
        why: "Malware often uses these ports to check in with a controller."
        todo: "Block the connection unless you know this program."
      technical: "network_dest regex :(4242|31337)$ — {{process.executable}}"
      mitre: { tactics: [TA0011], techniques: [T1571] }
      suggested_actions:
        - { tool: response.block_ip, args: { ip: "{{destination.ip}}" }, label: "Block it" }
      group_key: "USR-0002:{{process.executable}}:{{destination.ip}}"
    created_by: { type: human, id: "app:ek-laptop" }
```

## 7. Rules for the engine

1. Label-candidate rules never write labels; they produce candidates a human
   commits (prototype: "never auto-commit").
2. Alert rules never execute actions; `suggested_actions` are proposals.
3. A rule failing validation is disabled with a visible error, never
   silently skipped.
4. AI-drafted rules are saved with `enabled: false` until a human enables them.
