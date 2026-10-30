# What leaves your machine

**Status:** Draft v0 · 2026-10-01 · written for users, with spec links for
reviewers. The public version is this page without the "Spec" column.

**Short answer: nothing, unless you turn it on.** A fresh install of
Symbiot sends no data off your machine and opens no network port. There's
no telemetry, no crash reporting, no account and no "phone home"
(principle P1, decision D-006).

When you switch on a feature that does use the network, three things are
always true:

1. **It's off until you turn it on**, and only a person can turn it on.
   The AI can't (P3).
2. **You can see it while it's on.** The status bar changes from "127.0.0.1
   ONLY · NOTHING LEAVES THIS MACHINE" to an amber badge naming what's on.
3. **It's recorded** in the audit log, with who turned it on and when (P9).

## Everything that can use the network

| Feature | Default | What is sent | To whom | How you see it | Spec |
|---------|---------|--------------|---------|----------------|------|
| **Cloud AI model** (e.g. a hosted LLM for Explain or Copilot) | off. Local models, or no AI at all, work without it (D-013). | The prompt: the alert or question, with **secrets redacted first** (P6). Optionally host names, user names and private IPs masked too (`ai.cloud_mask_hosts`). | the AI provider **you** configure, with **your** API key | amber status badge; every AI message shows a LOCAL or CLOUD badge | `02-backend/02-ai-engine/privacy-guard`, `model-router`, `llm-providers` |
| **Feed updates** (threat-intel lists, the vulnerability database, GeoIP data) | off (`network.allow_feed_updates = false`) | A normal download request. **No machine identifiers** are added. | the feed URLs listed in settings | the traffic is labeled as Symbiot's own in every view | `03-agent/05-detection-modules/threat-intel`, `03-agent/06-assessment-modules/vuln-check` |
| **Route probing** (the hop chain on the Globe) | off (`routes.enabled = false`) | Probe packets with increasing TTL (like `traceroute`) toward destinations your machine already talks to; rate-limited | the network path to those destinations | "ROUTE PROBES ON" badge | `03-agent/03-event-pipeline/hop-path-routes` (D-045, Proposed) |
| **Cloud audit sources** (your own AWS / cloud account logs) | off. No source exists on a fresh install. | Read-only API requests using a credential **you** provide. Credentials that can write are rejected where the provider allows checking. | your own cloud accounts | "CLOUD SOURCES ON" badge | `03-agent/07-collection-modules/cloud-integrations` (D-047, Proposed) |
| **Encrypted DNS (DoH)** | off (`doh.enabled = false`) | Your DNS lookups, encrypted, **instead of** the plain lookups your machine already sends | the DoH resolver you choose (example default: `1.1.1.1`) | DoH settings show the resolver | `03-agent/09-traffic-and-privacy/doh-enforcement` |
| **Remote App ↔ Agent** (watching your server from your laptop) | off. The port opens only after the first `symbiot pair`. | Events and commands, over TLS 1.3 with pinned certificates, **between your own machines** | only Apps you paired with a one-time code | paired devices list; remote connections are audited | `03-agent/12-tool-api/remote-server`, `pairing-and-auth` |
| **MCP bridge** (letting another AI app use Symbiot's tools) | off (`mcp.enabled = false`) | Tool results go to the MCP client you run. **If that client uses a cloud model, those results reach that model's provider.** | the MCP client you start | write actions still need your confirmation in the App or CLI | `03-agent/12-tool-api/mcp-bridge` |

## Things that stay on your machine, even though they sound like they wouldn't

- **GeoIP and "where is this server"** are looked up in a database on your
  machine. Drawing the Globe sends nothing (`03-agent/03-event-pipeline/enrichment`).
- **Deep inspection (TLS interception)** decrypts traffic **locally**, for
  apps you pick one by one. Its private key never leaves
  `/var/lib/symbiot/keys/`. Turning it off removes the certificate from
  your trust stores (D-028).
- **The ML model** is trained on your machine, from your own labels
  (`03-agent/11-ml-engine`).
- **Everything Symbiot records** is stored encrypted on your machine
  (`03-agent/01-runtime/encrypted-storage`).

## Things Symbiot does that aren't "sending your data", listed anyway

- **Commands you run** in Symbiot's terminal, and actions you approve for
  the coding agent (for example installing a package), use the network the
  way they would in any terminal. Symbiot shows and logs them; it doesn't
  add anything to them.
- **Updates:** in v1 Symbiot doesn't check for updates by itself. You
  update through your package manager. (`RELEASE-AND-UPDATE.md` in Wave 2
  will cover this, and any future update check will be listed here
  first.)

## How to check us

- Watch Symbiot's own traffic in Symbiot. It's tagged `symbiot_self`.
- Or use any outside tool (`ss -tp`, `tcpdump`): with nothing turned on, you
  should see no connections from `symbiotd` or the App except to `127.0.0.1`.
- If you ever see something that contradicts this page, that's a security
  bug. Please report it as described in `SECURITY.md`.

*This page is kept in sync with the specs. Any feature that adds network
use must add a row here before it ships (a release checklist item, Wave 2).*
