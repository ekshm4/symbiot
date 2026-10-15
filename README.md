# Symbiot — GPT working copy

This independent copy uses the actual React frontend supplied in **Redesign preferences form**, connected to the existing Rust symbiotd Agent. The supplied layout, styles, navigation, Settings, globe and pointer interactions are preserved. All work is on branch gpt/frontend-replacement.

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

Open **http://127.0.0.1:5183**. The development bridge uses port **5184** and the Agent uses **/tmp/symbiot-gpt/symbiotd.sock**, separate from the original repository's development session.

The browser bridge is an operator: it reads data and proposes plans, and the Agent refuses human confirmation through it. Use the native desktop app for confirmations. A browser request cannot change the bridge's actor identity.

## Start components separately

Terminal 1, from this directory:

```bash
cd agent/symbiotd
cargo build --offline
SYMBIOT_DEV_DIR=/tmp/symbiot-gpt ./target/debug/symbiotd --dev
```

Terminal 2:

```bash
cd app
SYMBIOT_SOCKET=/tmp/symbiot-gpt/symbiotd.sock npm run app:dev
```

For a browser, run the bridge from this directory in another terminal:

```bash
node tools/dev/bridge.mjs --socket /tmp/symbiot-gpt/symbiotd.sock --port 5184
```

Then run VITE_SYMBIOT_BRIDGE=http://127.0.0.1:5184 npm run dev from app/.

Without an Agent the frontend shows disconnected/unavailable states and retries automatically with 1–30 second backoff. Retained data is labeled as a snapshot. There is no production demo mode.

## Connected capabilities

Home, notifications and alert details read real alerts. Globe and Services tree read destinations, program rollups and visible processes. Core and Modules show reported metrics and health. River and Event stream use recorded events. Rules, Plans, Audit log, and Review & label use their existing Agent methods. Supported changes go through plan and confirmation gates; triage reports whether it persisted.

Settings preserves appearance and endpoint preferences. AI supports Ollama, OpenAI-compatible APIs and Anthropic through the supplied native HTTP transport. It starts disabled, discovery is user initiated, credentials remain session-only, and imports/exports exclude credentials. Context is opt-in and redacted; provider failures are shown. AI does not execute tools or commands.

## Current limitations

- The default stable-Rust development build uses the **/proc poller**. Short-lived processes/connections can be missed; the UI shows the Agent's capture-method note. Kernel probes need the separate eBPF toolchain and feature.
- Destination counts are sightings, not open sockets. No GeoIP database/coordinates ship, so the globe retains its geography and destination list without fabricated pins or a home location. Process CPU is a lifetime average; signatures are not reported.
- The frontend keeps at most 2,000 events. The Agent returns a newest-first window of at most 1,000 with a tail cursor rather than historical pagination. A large recovery gap is flagged.
- Blocking/unblocking an address currently returns **applied: false**. Plans and step results show that limitation; the frontend never claims a firewall change that was only recorded.
- Rule editing, module toggles, plan pause/resume and remote pairing are not served by this build. Plan cancellation/retry/skip, destination verdicts, client revocation and capture changes follow the Agent's profile and actor gates.
- Deep inspection, Privacy policies, Training, Terminal, Diff & checkpoints, and Canvas remain navigable and explain the missing service. They perform no simulated operations.
- Review decisions update alerts; there is no training backend. AI calls are not added to the Agent audit log because no AI activity-ingestion method exists; the interface does not claim otherwise.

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
