# GPT frontend replacement handoff

## Boundaries and reference

Work lives only in symbiot-gpt/, on branch gpt/frontend-replacement. The sibling symbiot/ is a separate, independently changing repository. Do not copy its later changes over this work. Redesign preferences form/ is the visual and interaction reference; symbiot-docs/ supplies backend contracts only. All three siblings are read-only for this task.

The copy began at b858a50 with uncommitted frontend import work. Local commit bf6d5e5 preserves that starting state, including the original supplied controller, JSX and assets. Browser comparisons reconstruct their reference from that checkpoint, so they do not need the sibling frontend at test time.

## What changed

- The normal entrypoint mounts the supplied React app. Its supplied JSX, CSS, vendor design-system components, local icons and atlas are used directly. The previous product shell is not mounted; its useful protocol code and tests remain.
- Runtime resources and live-to-view adapters are in app/src/design/runtime.ts and models.tsx. They read real status, events, alerts, destinations, process rollups/tree, rules, plans, audit records and paired clients, plus read-only capture configuration. Empty/failed/unavailable resources do not acquire fixture values.
- Normal startup has no fake Agent, synthetic event timer, sample threat cards, canned AI replies or simulated operation results. The unused fixture module and legacy entrypoint backup were removed. Unsupported screens retain navigation and explain the absent service.
- Tauri uses the Unix socket. Socket calls run off the webview thread; writes are serialized, responses are matched by ID, stale connections reopen, and client disposal unsubscribes. Browser development uses an operator bridge with a shared RPC connection; it strips attempted actor overrides and cannot confirm human actions.
- Supported writes use plan/confirm/execute. Confirmation uses the supplied modal and Agent-computed step descriptions. Results retain denials and applied:false. Plan cancellation/retry/skip, backend-provided undo proposals and alert triage use their real methods; triage reports persistence. Destination sightings are not represented as open sockets; coordinates, signatures and missing CPU measurements are not invented.
- The supplied Settings persist appearance/endpoints and support Ollama, OpenAI-compatible APIs and Anthropic. Native HTTP uses the supplied network crate and is registered in Tauri. AI starts disabled. Context is opt-in, secret scans run before requests/display, and the existing native privacy guard scans prompt/answer text. Credentials remain session-only and are excluded from settings exports. Native cancellation stops waiting and prevents late results from updating the conversation; the underlying HTTP request may complete or time out.
- The copied daemon now filters tools by actor type while retaining qualified actor identity for audit. A real-socket regression covers human:local-app and operator:dev-bridge. The reload test now waits for a served handshake rather than socket creation before signaling; socket bind occurs before signal handlers are installed.
- The tool-coverage gate recognizes served RPC methods separately from tools, exports descriptors to a fresh temporary directory, and passes with zero dangling production calls.

## Start

From app/, run npm ci once, then npm run live for a desktop window or npm run live:browser for http://127.0.0.1:5183. The launcher builds the Agent, starts it from agent/symbiotd so rules load, waits for its socket, then starts the UI. Native prerequisites are already installed on this machine; the existing SDK fallback is used only if pkg-config cannot find them.

Defaults are /tmp/symbiot-gpt for development state, port 5183 for Vite and port 5184 for the browser bridge. The app identifier is dev.symbiot.gpt. Production/system socket candidates remain supported; SYMBIOT_SOCKET selects an explicit socket. The default development candidate belongs to this copy. The launcher refuses a running Agent on its socket, removes a stale socket, and terminates only its own child process groups on shutdown.

The root README includes separate-terminal commands and limitations. No remote push, merge, packaging release or publication was performed.

## Verification

- Frontend production build and TypeScript checks passed.
- Existing frontend suite plus replacement runtime tests: 855 passed. The final targeted run passed nine runtime tests and five preference/redaction tests; combined with the 847 existing tests, 861 frontend tests were validated.
- Native workspace: 48 passed, including concurrent RPC framing, native identity, text redaction and two network-crate tests using an actual local HTTP fixture.
- Agent suite: 314 passed, including the qualified-actor capability regression and both reload cases after the readiness fix.
- Browser acceptance: eight passed. Seven behavioral cases cover all screens in both themes, guarded plan confirmation/denial/unapplied results, disconnect/reconnect, triage, Settings persistence and all three AI provider protocols. Provider calls use intercepted test responses, with no real credentials or paid calls.
- One browser presentation case makes 34 shell screenshot comparisons against the supplied reference and checks computed theme styles on all 17 original screens. Backend-dependent content and unavailable pages are checked behaviorally; this does not claim pixel equality between real data and sample screen content. The animated globe is excluded from shell image comparison and was exercised in the browser smoke pass.
- A separate live Chrome smoke pass opened all original screens and Settings against this copy's daemon with no JavaScript errors. The actual Agent loaded three rules, and real event/process/destination data appeared.
- tools/dev/check-replacement.mjs passed ten checks against the real Agent and bridge: reads, tool discovery, guarded plan creation, a confirmed documentation-address operation returning unapplied, refusal of spoofed browser confirmation, and audit verification. It never applies a firewall rule.

## Remaining limitations

This work connects existing services only. The development Agent is a /proc build; eBPF needs its feature and toolchain. No GeoIP coordinates/database, ML training, watched terminal, privacy policy/TLS inspection backend, checkpoint/restore service, or canvas execution service was added. Their screens state that limitation. Rule editing, module toggles and plan pause are unavailable. Agent profile/actor refusals remain enforced. Remote pairing remains unavailable.

The Agent event query is a newest-first window with a tail cursor, not a historical pagination API. The UI retains at most 2,000 events and flags a large recovery gap. It makes no daily-total claim. AI has no Agent audit-ingestion method, so AI calls are not presented as part of that audit chain. Model-generated actions are suggestions and never executed automatically.

The native workspace builds and its tests pass. This task did not automate OS-level titlebar dragging, resizing, tray recovery or a packaged installer. Existing harmless Rust compiler warnings and Vite's large-chunk warning remain.
