# Contract: Config Schema

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/01 (loads), every Agent module (own section), app settings UI, 03-agent/13 CLI

## 1. Agent — `/etc/symbiot/symbiotd.toml`

```toml
[agent]
name = "ek-laptop"              # display name; default = hostname
log_level = "info"              # error|warn|info|debug|trace

[capture]
enabled = true
queue_capacity = 50000          # events
rate_limit_eps = 5000           # events/second sustained (leaky bucket)
burst = 20000

[storage]
events_max_days = 30
events_max_gb = 5
alerts_max_days = 180
audit_max_days = 365

[actions]
active_profile = "routine-maintenance"

[remote]
listen = false                  # enabled automatically by first `symbiot pair`
port = 47443
remote_operator = false         # D-018

[network]
allow_feed_updates = false      # D-034; CVE/IOC/GeoIP auto-updates

[kill_switch]
operator_auto_trigger = false   # D-016
allowlist = ["loopback", "paired_apps", "dns_resolver", "ssh_inbound"]

[modules.file_watch]
enabled = true
# … each module owns its own [modules.<id>] table, validated by its config_schema
```

Rules:
1. Unknown keys → startup warning (not failure); unknown `[modules.x]` →
   ignored with warning.
2. Invalid value → that module fails to start; Agent keeps running.
3. Changes via `config.set` are written atomically and applied with
   `reconfigure` where possible.
4. Every config change is audited with before/after (redacted).

## 2. App — `~/.config/symbiot/app.toml`

```toml
[ui]
theme = "dark"                  # dark|light|system
view_mode = "simple"            # simple|pro (D-025)
motion = true                   # prototype prop "motion"
event_rate_sec = 3              # prototype prop "eventRateSec" (ticker pace, 1–10)
font_scale = 1.0                # 0.9–1.4

[ai]
enabled = false                 # true once a model is added (D-013)
audit_prompts = false

[[ai.providers]]                # see llm-provider-interface.md
id = "ollama-home"
kind = "openai_compatible"
base_url = "http://127.0.0.1:11434/v1"
enabled = true

[[ai.routes]]
role = "explain"
mode = "single"
models = [{ provider_id = "ollama-home", model = "llama3.1:8b" }]
allow_cloud = false

[coding]
sandbox = "bubblewrap"          # D-019
sandbox_network = true
confirm_every_write = true      # true in Simple mode (D-026)

[onboarding]
completed = false
```

`agents.toml` holds paired Agents (see auth-and-pairing).
