# Contract: Event Schema

**Version:** 1.1.0 · **Status:** Draft-frozen (1.1.0 additive, rebuild) · **Owner:** 00-foundation
**Used by:** every Agent section (producers), App views (consumers)

One normalized JSON shape for every observation, from every source.
Field names follow ECS-style dotted naming so they are familiar to
engineers. Serialized as JSON objects with **nested** keys (the dotted names
below are paths).

## 1. Envelope (required on every event)

| Field | Type | Notes |
|-------|------|-------|
| `schema.version` | string | `"1.0"` |
| `@timestamp` | string | RFC 3339 UTC with microseconds, time the thing happened |
| `event.id` | string | ULID, unique per Agent |
| `event.ingested` | string | RFC 3339, time the Agent normalized it |
| `event.kind` | enum | `event` · `state` · `metric` · `finding` |
| `event.category` | enum | see §2 |
| `event.type` | enum | see §2 |
| `event.action` | string | producer-specific verb in `snake_case`, e.g. `exec`, `connect`, `dns_query`, `file_modify` |
| `event.outcome` | enum | `success` · `failure` · `unknown` |
| `event.module` | string | producing module id, e.g. `capture.process`, `file_watch` |
| `event.sequence` | integer | monotonic per Agent |
| `agent.id` | string | stable Agent UUID |
| `agent.version` | string | semver |
| `host.hostname` | string | |
| `symbiot.redactions` | array | `[{ "field": "http.request.headers.authorization", "reason": "auth_header" }]`, empty if none |

`event.kind`:
- `event` — something happened (exec, connect, write)
- `state` — a snapshot (inventory item, open port list)
- `metric` — a measurement (disk %, load)
- `finding` — an assessment result (failed config check, vulnerable package, exposed secret)

## 2. Categories and types

| `event.category` | allowed `event.type` | Typical producer |
|------------------|---------------------|------------------|
| `process` | `start`, `end`, `change` | capture.process, kernel_watch |
| `network` | `connection`, `start`, `end`, `denied`, `allowed` | capture.network, kill_switch |
| `dns` | `protocol`, `info` | capture.dns, dns_watch |
| `file` | `creation`, `change`, `deletion`, `access`, `info` | capture.file, file_watch |
| `syscall` | `info`, `change`, `admin` | kernel_watch |
| `device` | `connection`, `end`, `access`, `denied` | capture.device, usb_guard, media |
| `authentication` | `start`, `end`, `info` | log_stream, kernel_watch |
| `iam` | `user`, `group`, `change`, `admin` | kernel_watch, response |
| `package` | `installation`, `deletion`, `info` | system_map, dependency_scan |
| `configuration` | `change`, `info` | config_check, cron_watch |
| `vulnerability` | `info` | vuln_check |
| `secret` | `info` | secret_scan |
| `malware` | `info`, `denied` | threat_scan, threat_intel |
| `host` | `info`, `change` | system_map, health_probes |
| `container` | `start`, `end`, `change`, `info` | container_watch |
| `log` | `info` | log_stream |
| `web` | `access`, `denied`, `change` | traffic_inspection, header_policies |
| `ml` | `info` | ml_engine (anomaly scores) |
| `action` | `start`, `end`, `denied`, `change` | action_executor (plan/step lifecycle) |
| `ai` | `info`, `start`, `end` | App AI layer via tool `ai.record` |
| `agent` | `start`, `end`, `change`, `error` | runtime (self events, self-audit) |
| `cloud` | `info` | cloud_integrations (added 1.1.0, D-047) |

Adding a category or type is a **minor** version bump.

## 3. Field groups (use when relevant)

### process
`process.pid` int · `process.ppid` int · `process.name` string ·
`process.executable` string · `process.args` string[] (redacted) ·
`process.command_line` string (redacted) · `process.working_directory` ·
`process.start` timestamp · `process.exit_code` int ·
`process.user.id` int · `process.user.name` · `process.group.id` ·
`process.hash.sha256` · `process.signed` bool ·
`process.parent.pid` / `.name` / `.executable` ·
`process.lineage` string[] (names root→self, max 16) ·
`process.container.id`

### network / source / destination
`network.transport` (`tcp`/`udp`/`icmp`) · `network.direction`
(`inbound`/`outbound`/`internal`) · `network.bytes` · `network.packets` ·
`network.community_id` ·
`source.ip` · `source.port` · `destination.ip` · `destination.port` ·
`destination.domain` · `destination.geo.country_iso_code` ·
`destination.geo.city_name` · `destination.geo.location` `{lat, lon}` ·
`destination.as.number` · `destination.as.organization.name`

### dns
`dns.question.name` · `dns.question.type` · `dns.response_code` ·
`dns.resolved_ip` string[] · `dns.resolver`

### file
`file.path` · `file.name` · `file.directory` · `file.size` ·
`file.mode` (octal string) · `file.uid` · `file.gid` · `file.owner` ·
`file.hash.sha256` · `file.mtime` · `file.previous.hash.sha256` ·
`file.diff` (text, redacted, max 4 KB, only for watched text files)

### syscall
`syscall.name` · `syscall.nr` · `syscall.args` (redacted, max 6) ·
`syscall.return`

### device
`device.type` (`usb`, `camera`, `microphone`, `audio_out`, `nic`, `block`) ·
`device.path` · `device.vendor_id` · `device.product_id` ·
`device.serial` · `device.name` · `device.class` (e.g. `hid`, `storage`) ·
`device.accessor.pid` / `.name`

### user / iam
`user.id` · `user.name` · `user.target.name` · `user.effective.id`

### package
`package.name` · `package.version` · `package.type`
(`deb`,`rpm`,`pacman`,`npm`,`pip`,`cargo`) · `package.path` (lockfile or install path)

### vulnerability
`vulnerability.id` (e.g. CVE id) · `vulnerability.severity`
(`low`,`medium`,`high`,`critical`) · `vulnerability.score.base` ·
`vulnerability.fixed_in` · `vulnerability.description` (short)

### secret
`secret.type` (`aws_key`, `ssh_private_key`, `env_file`, …) ·
`secret.location` (path or `git:<repo>@<commit>:<path>`) ·
`secret.fingerprint` (sha256 of value — **never the value**) ·
`secret.exposure` (`world_readable`, `committed`, `public_repo`, `plaintext`)

### config (findings)
`config.policy.id` · `config.check.id` · `config.check.result`
(`passed`,`failed`,`not_applicable`,`error`) · `config.check.remediation`

### container
`container.id` · `container.name` · `container.image.name` ·
`container.runtime` (`docker`,`podman`)

### log
`log.file.path` · `log.source` (`file`,`journald`,`syslog`) ·
`log.level` · `message` (redacted)

### web (traffic inspection)
`url.domain` · `url.path` · `http.request.method` ·
`http.response.status_code` · `http.request.bytes` · `http.response.bytes` ·
`http.request.headers` object (redacted) · `http.response.headers` object
(redacted) · `tls.version` · `symbiot.policy.id` · `symbiot.policy.effect`
(`stripped`,`rewritten`,`blocked`,`none`)

### ml
`ml.model.version` · `ml.score` float · `ml.threshold` float ·
`ml.is_anomaly` bool · `ml.features_ref` (event ids)

### action
`action.plan.id` · `action.step.id` · `action.tool` · `action.actor.type` ·
`action.state` (see action-schema)

### cloud (added 1.1.0, D-047)
`cloud.provider` (`aws`/`azure`/`gcp`/`m365`/`github`) · `cloud.account.id` ·
`cloud.region` · `cloud.service.name` · plus `event.action`, `user.name`,
`source.ip`

### destination.route (added 1.1.0, D-045 — present only when route probing is on)
`destination.route.hops[]` (`{ip, country, asn}`, `*` for silent hops) ·
`destination.route.countries` (collapsed chain, e.g. `RW → KE → RU`) ·
`destination.route.unusual` (bool)

### symbiot (product-specific)
`symbiot.labels.training` (`normal`/`suspicious`/`anomaly`/`exclude`, set by
a human) · `symbiot.tags` string[] · `symbiot.project` · `symbiot.raw_ref`
(pointer to raw capture record if retained)

New tags used in the rebuild: `destination_verdict_change`, `route_unusual`,
`compliance_change`, `symbiot_self` (Symbiot's own outbound traffic).

## 4. Rules for producers

1. Required envelope fields always present.
2. Omit fields you do not have — never send empty strings or fake values.
3. Redact before emitting (principle P6); record each redaction.
4. Max event size 64 KB serialized; truncate long text fields and add
   `symbiot.tags: ["truncated"]`.
5. Timestamps are UTC.
6. IPs are strings in canonical form (IPv6 compressed).

## 5. Redaction reasons (enum)

`auth_header` · `cookie` · `api_key` · `password` · `private_key` ·
`token` · `env_secret` · `body` · `pii` · `custom_rule`

## 6. Example

```json
{
  "schema": {"version": "1.0"},
  "@timestamp": "2026-07-09T19:59:03.412881Z",
  "event": {"id": "01J2Z7Q9M3K8X4R2T6V0B5N1CH", "ingested": "2026-07-09T19:59:03.414002Z",
            "kind": "event", "category": "network", "type": "connection",
            "action": "connect", "outcome": "success",
            "module": "capture.network", "sequence": 88213},
  "agent": {"id": "7c0e…", "version": "0.1.0"},
  "host": {"hostname": "ek-laptop"},
  "process": {"pid": 3990, "name": ".sysupd", "executable": "/tmp/.sysupd",
              "signed": false, "parent": {"pid": 812, "name": "cron"},
              "lineage": ["systemd", "cron", ".sysupd"]},
  "network": {"transport": "tcp", "direction": "outbound"},
  "destination": {"ip": "91.207.4.18", "port": 4242,
                  "geo": {"country_iso_code": "BG", "city_name": "Sofia",
                          "location": {"lat": 42.70, "lon": 23.32}}},
  "symbiot": {"redactions": []}
}
```
