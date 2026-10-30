# Symbiot

This repository contains the React/Tauri desktop app, the Rust `symbiotd` Agent, packaging and release tools, and the project's planning/spec documents. It is under development and has not been publicly launched. A default clone has the complete project; the separate Agent-only branch remains useful when building packages without the desktop source.

Start with `app/` for the desktop, `agent/` for the daemon, [packaging](packaging/README.md) for install/build tooling, [implementation guides](docs/GPT-HANDOFF.md) for current verification, and [project-docs](project-docs/README.md) for plans, contracts and product specs. The old `symbiot-docs` repository is a read-only archive for historical feasibility evidence. The `gpt/agent-release-v0.1.0` branch contains the isolated Agent prerelease build.

The daemon can also run without the desktop on monitored computers. See [standalone Agent and SSH control](docs/standalone-agent.md) and the [verified 80% delivery tracker](docs/BUILD-TO-80.md). Release packages are not published until their Ubuntu build and install checks pass.

## Run the desktop app

From this directory:

```bash
cd app
npm ci
npm run live
```

The launcher builds the Agent, starts it from its rule directory, waits for its socket, then opens the Tauri window. Linux needs Rust, Node, GTK3 and WebKitGTK 4.1 development libraries. The launcher uses one Cargo build job. Press Ctrl+C to stop its processes.

## Run in a browser

```bash
cd app
npm run live:browser
```

Open **http://127.0.0.1:5183**. The development bridge uses port **5184** and the Agent uses **.local/state/symbiotd.sock** in this copy. History and encrypted settings live in that private, Git-ignored folder and survive temporary-directory cleanup. SYMBIOT_DEV_DIR can select a different folder.

The browser bridge is an operator: it reads data and proposes plans, and the Agent refuses direct command execution and human confirmation through it. Use the native desktop app for confirmations. A browser request cannot change the bridge's actor identity.

## Start components separately

Terminal 1, from this directory:

```bash
cd agent/symbiotd
cargo build --offline
SYMBIOT_DEV_DIR="$PWD/../../.local/state" SYMBIOT_WORKSPACE="$PWD/../.." ./target/debug/symbiotd --dev
```

Terminal 2:

```bash
cd app
SYMBIOT_SOCKET="$PWD/../.local/state/symbiotd.sock" npm run app:dev
```

For a browser, run the bridge from this directory in another terminal:

```bash
node tools/dev/bridge.mjs --socket "$PWD/.local/state/symbiotd.sock" --port 5184
```

Then run VITE_SYMBIOT_BRIDGE=http://127.0.0.1:5184 npm run dev from app/.

Without an Agent the frontend shows disconnected/unavailable states and retries automatically with 1–30 second backoff. Retained data is labeled as a snapshot. There is no production demo mode.

## Connected capabilities

Home, notifications and alert details read real alerts. Globe and Services tree read destinations, program rollups and visible processes. Core and Modules show reported metrics and health. River and Event stream use recorded events. Rules, Plans, Audit log, and Review & label use their existing Agent methods. Supported changes go through plan and confirmation gates; triage reports whether it persisted.

Settings preserves appearance and endpoint preferences. AI supports Ollama, OpenAI-compatible APIs and Anthropic through the supplied native HTTP transport. It starts disabled, discovery is user initiated, credentials remain session-only, and imports/exports exclude credentials. Context is opt-in and redacted; provider failures are shown. AI does not execute tools or commands.

USB/disk connections and network interface changes feed River and Event stream. Startup inventory is identified as state, with readable device names. Settings lists active, limited and unavailable capture sources. Device monitoring can be disabled with [capture.device] enabled=false in the Agent TOML file and reloaded with SIGHUP.

The desktop Terminal has Command and Ask AI modes with Warp-style result blocks. Commands you enter run immediately on Run or Enter and are audited; AI shell suggestions use Review command and require approval. AI text/code is formatted safely and never executes on its own. The desktop uses a native Linux PTY with xterm rendering for interactive editors, monitors, pagers and prompts. Keyboard input, Ctrl+C, resizing and alternate-screen programs work in a persistent Bash session; navigating to another page keeps it running. Alternate-screen applications fill the main pane while app navigation stays visible; the command composer returns when the program exits. Bash reads your .bashrc, and nvim uses its installed executable, normal configuration and own colorscheme. RGB colors and application palettes are preserved when resizing. Directory changes are saved by the Agent; variables and aliases last for the live session. Completed history is redacted; live interactive screens stay in memory and full-screen contents are not saved. The legacy Agent command runner remains bounded to 20 seconds for clients without the desktop PTY.

Deep inspection and Privacy policies use an explicit local HTTP proxy. Review & label, gated local model training, watched commands, Agent/workspace-file checkpoints, and saved Canvas review routing use persisted Agent services. Changes require the appropriate actor and plan confirmation.

## Current limitations

- The launcher builds process eBPF probes by default; unavailable privileges cause a visible /proc fallback, which misses brief programs. TCP kernel probes are implemented with an explicit socket-polling fallback; their live privileged acceptance on this PC is still pending. UDP remains socket polling. DNS payload capture, general security syscalls, file activity, and camera/microphone opens remain unfinished. Device NIC changes use one-second polling, rather than rtnetlink notifications.
- GeoIP requires a separately installed local City MMDB. This working copy has an ignored DB-IP database and a saved approximate origin; they are not bundled in a checkout. Unknown coordinates stay unknown, and map lines represent endpoint relationships rather than measured routes.
- The frontend retains at most 2,000 events. The Agent returns a newest-first window of at most 1,000 with a tail cursor rather than historical pagination. Large recovery gaps are flagged.
- Firewall response still reports applied:false without its privileged helper. Rule enable/disable is saved, while full rule editing, individual module switches, plan pause/resume and remote pairing remain unfinished.
- HTTPS is tunneled without decryption. The legacy Agent command runner is unprivileged, non-interactive and time-limited; the desktop PTY supports interactive commands. ML training uses the observed desktop feature schema; the complete scoring/alert pipeline remains unfinished. Canvas saves event-review routing rather than executing arbitrary workflows.
- AI context is opt-in, credentials stay in session memory, and AI cannot confirm actions. AI calls are not yet ingested into the Agent audit log.

## Checks

```bash
cd app
npm run build
npm test -- --maxWorkers=1 --minWorkers=1
npm run test:e2e
cargo test --offline --workspace --manifest-path src-tauri/Cargo.toml
```

Browser tests use Chrome by default; PLAYWRIGHT_CHANNEL=chromium selects installed Playwright Chromium. Tests generate an isolated reference frontend from the local checkpoint and do not modify sibling repositories. Comparisons cover the supplied shell and theme styling for all 17 original screens; live-data content and unavailable states have separate behavioral tests.

Agent checks, from this directory:

```bash
cd agent/symbiotd
cargo test --offline -- --test-threads=1
```

With this copy's Agent and bridge running, node tools/dev/check-replacement.mjs checks real data, plan gates, an unapplied documentation-address firewall result, browser confirmation denial (including a spoofed actor), and audit-chain verification.

See docs/GPT-HANDOFF.md for the verification record.
