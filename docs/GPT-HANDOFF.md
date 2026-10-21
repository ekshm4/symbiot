# Verified completion, standalone Agent, SSH control and TCP capture (2026-10-19)

The user authorized the full 80% delivery plan and added standalone Agents for
other PCs with this desktop as the control center. Security comes first; test on
this PC only; prepare narrowly scoped administrator installation. All source,
state and artifacts remain in symbiot-gpt. The original symbiot stays untouched.

The 945-behavior catalog and reviewed-binding runner are in tools/dev. Target is
756 current verified behaviors; candidate scope is 829. The old 50–60% figure was
an estimate. The evidence audit is not complete: unverified does not mean absent.
See docs/BUILD-TO-80.md. Receipts invalidate on source/catalog/review changes.
No completion claim can be based on test counts or skipped privileged checks.

The Agent supports --gpt with isolated lock/config/state/socket/group and rules
paths, --build-info for actual compile capabilities, and --relay for fixed SSH
stdio RPC forwarding. The new Agent-only package builder is packaging/gpt/build.py.
It checks feature metadata, derives libc requirements from actual ELF files,
packages no desktop dependencies or fixtures, and builds without root. Its service
and CLI use GPT paths. Upgrade scripts stop only GPT, back up state plus key with
private permissions, and preserve data on removal. Installed upgrade/rollback is
not verified. See docs/standalone-agent.md for exact setup and connection steps.

The desktop saves machine metadata locally and offers explicit SSH connection in
Settings and the machine menu. OpenSSH retains key/host verification ownership;
strict host checking and no host-key updates are enforced. No passwords, private
keys, custom remote commands, forwarded public port or automatic connection on
save are added. SSH runs only /usr/lib/symbiot-gpt/symbiotd --relay. A bounded ready
header establishes that it reached the remote Unix socket before exposing the
private local connection. OpenSSH configuration aliases/jump hosts and reverse
connections are not supported. SSH group access is owner access, not viewer-role
certificate pairing. SSH confirmation audit identity is human:ssh-app.

Native RPC and subscriptions use a connection generation. Native system.push and close notifications now reach the desktop immediately, status polling is single-flight, and delayed replies cannot overwrite newer push/close state or update a disposed client. A push during an in-flight status poll queues a fresh read. Delayed subscriptions are explicitly cleaned up against their original generation. Plan view data and confirmation callbacks retain their origin; dialogs name the target machine. Assistant conversations persist locally across pages and restarts, are separated by selected computer, and can be cleared from Settings. Switching machines clears observations and AI context, then restores that computer’s own conversation. Active local terminal commands prevent switching. PTYs pin their original local connection and cannot
be opened against SSH. Idle PTYs/renderers are refreshed on Agent reconnection.
GPT automatic discovery no longer falls back to the original system Agent.
Explicit SYMBIOT_SOCKET overrides remain available.

TCP capture now has a shared fixed record ABI, eight connect/accept/listen/close
kprobes, bounded runtime BTF layout resolution, exact process start identity,
canonical IPv4/IPv6 conversion, measured byte totals and ring-loss reporting.
The TCP loader is independent of process capture; failure does not disable the
polling fallback. UDP remains polling; DNS payload, file and syscall sources are
unfinished. A live privileged TCP test exists but is ignored unless explicitly
requested with the required kernel privileges. Compilation and layout resolution
are not proof of successful attachment or the documented latency budget. This
session has no effective capabilities; fallback remains visible. Fast kernel
ring draining does not accelerate expensive /proc process inventory scans.

Custom capture redaction rules now initialize the real normalizer and reload atomically before other configuration changes. Network metadata is redacted before cache/rollup observation as well as before final storage; an explicit producer pass avoids double counting late redactions. The prepared service grants BPF/perfmon and inspection/resource capabilities, without speculative firewall or general sysadmin capabilities.

JSON pointers now locate captured values during final redaction and truncation. Arrays, nested arrays and literal object keys containing dots, brackets, slashes or tildes are scanned correctly. CIDR response guards parse and canonicalize networks, reject invalid input, and protect ranges containing loopback or supplied resolver, gateway and paired App addresses. Live protected-address discovery and actual firewall enforcement remain unfinished. The GPT service and data paths are protected alongside the original names. Storage resumes strictly above 5% free space. Native shell creation, command start and machine switching share a transition lock to prevent inverted lock acquisition.

Readiness notification now follows service/rule/signal-handler initialization,
so clients do not get READY before the request server can answer. The local SSH
acceptance harness waits for an actual handshake, uses disposable keys and an
unprivileged loopback SSH server, and changes no user/system SSH configuration.
It explicitly runs the native SSH and real interactive PTY acceptance cases. Both relay directions forward and flush available chunks without waiting for the session to close.
A user-run sshd refuses Unix socket forwarding; fixed stdio relay avoids relying
on that privilege. Local testing does not establish operation on a second PC.

Validation: the security-slice script passed the reviewed coverage audit (18 current bindings), Agent suites with and without eBPF, eBPF object compilation, package isolation/build, native connection regressions, authenticated real SSH relay, and live PTY acceptance including terminal/switch races. Package dependency discovery now uses dpkg-shlibdeps against the actual Agent and eBPF binaries; the resulting package test and build passed. Frontend TypeScript and production build passed after chat persistence, provider options, status polling and alternate-screen detection changes. The last production browser run had two failures (status-banner event delivery and alternate-screen full-screen detection); fixes are in place, but that browser suite has not been rerun. Administrator installation, live privileged capture and installed upgrade/rollback remain unverified; the overall 80% objective is not yet achieved.

---

# Full-screen apps and system editor configuration (2026-10-16)

Alternate-screen applications now fill the main content pane edge to edge. The app's top navigation, sidebar and status bar remain visible. Terminal-specific heading, working-directory strip, command history, running-command toolbar and composer are hidden until the application leaves the alternate screen. A small floating Terminal actions menu provides Ask AI, interrupt and close without reserving editor space. Leaving the program restores the command UI and focus. Detection follows terminal buffer changes and parses alternate-screen control sequences, so it applies to nvim, less, htop and other alternate-screen applications rather than matching command names.

Native Bash startup now reads the user's .bashrc through an in-memory rc file, preserving PATH, aliases, environment and existing prompt hooks before adding private block markers. No user shell/editor configuration is edited. Shell history remains disabled in favor of redacted Agent history. Commands use the actual installed binaries; normal Neovim startup retains HOME, XDG configuration and NVIM_APPNAME, so its own init, plugins and colorscheme apply. No clean/config-bypass options are added to a user's command.

The renderer preserves application RGB colors, OSC palette changes and background colors during resize and page navigation. App theme defaults are set before a new command, rather than repeatedly resetting an active program's palette. The renderer's background also fills unused fractional cell space. Installed Symbols Nerd Font families are optional font fallbacks for editor icons.

References: [Warp full-screen apps](https://docs.warp.dev/terminal/more-features/full-screen-apps), [Neovim TUI color capabilities](https://neovim.io/doc/user/tui/). Native validation passed: all three PTY tests, including Bash rc exports/aliases, existing prompt hooks preserving a nonzero exit status, the actual installed Neovim using normal XDG/NVIM_APPNAME config, configured RGB highlights and saving a file. Baseline editor/monitor/pager, prompted input, resizing, shell persistence and interruption checks also passed. GUI shell startup has a visible loading state and allows slow user initialization (including Conda); deterministic tests use isolated HOME/XDG fixtures rather than changing user configuration. Five browser cases, fifteen frontend unit cases, all three explicit PTY cases, the production frontend and native desktop builds passed in that prior change.

---

# Interactive desktop terminal (2026-10-16)

The desktop Terminal now runs commands in an unprivileged Linux PTY owned by the Tauri App, following the terminal protocol ownership boundary. xterm renders raw terminal output and forwards keyboard/paste input; terminal resizing updates TIOCSWINSZ. This supports interactive applications generally, including editors, process monitors, pagers and password prompts, without a per-command timeout. Bash stays alive between blocks, preserving its working directory, environment, aliases and job control. A private per-session prompt marker closes blocks; output never becomes shell instructions. The command composer is hidden while a program runs and returns with focus after it exits. The live renderer and PTY survive page navigation. Ask AI remains separately available while a program runs. Bash writes no separate unredacted shell history file.

The Agent still checks the local-human identity and execution profile, audits session operations, and persists redacted command history and cwd. AI review creates a native_session terminal.run plan; confirmation issues a single-use command permit bound to the session and exact command hash, and the native App claims it before starting. The operator browser bridge cannot use terminal.session or spoof a human actor. Input goes only to an active program, and profile changes are checked before subsequent input. Close session kills the foreground job and shell. Live terminal data is bounded in memory; full-screen editor/monitor contents are omitted from persisted history. Live screens retain terminal semantics and are not redacted in place; the header explicitly says Saved history masked. AI explanations only attach the selected redacted saved output when requested.

The older noninteractive Agent terminal.run service remains available for other clients with its existing 20-second bound. The desktop now uses native term_open/run/input/resize/poll/close IPC. This supersedes the PTY limitation in historical sections below. Remote shells are entered by running ssh normally; no network connection is initiated automatically. Shell initialization currently uses Bash without startup rc files; live shells do not survive quitting the App.

Validation: 39 Agent desktop/confirmation/socket tests passed, including local-human-only PTY access, profile checks, exact-command/session binding, single-use AI permits and redacted history. Fifteen focused frontend tests passed. All five production browser cases passed, including live key routing, resize, page navigation, close/reopen, focus restoration and AI confirmation before native execution. The production frontend and native Linux desktop executable built successfully; the Agent with eBPF support also built. Actual nvim editing and saving, top, less, prompted input, persistent cwd/environment, a 21-second command and Ctrl+C were exercised against the local Agent. All three native PTY tests also passed on the final source, including actual program execution and confirmed process cleanup; no ignored tests were skipped in that explicit run. Missing saved working directories fall back to an existing desktop directory.

---

# Terminal Command / Ask AI modes and Warp-style blocks (2026-10-16)

This supersedes the confirmation flow described below. The user explicitly requested that their typed commands run without a second approval, while AI-originated commands still require approval. Terminal now has an explicit Command / Ask AI toggle. Command mode sends a local-human-only terminal.run RPC immediately on Run or Enter; it honors the execution profile, rejects a root shell, records requested/started/failed audit entries and saves redacted command history. Generic AI tool calls still require a plan. Direct execution and confirmation are bound to the identity established by the connection hello, so an operator cannot supply a human actor alongside a command, confirmation or repeated hello to elevate itself. The browser bridge remains an operator and cannot execute commands directly.

Ask AI mode uses the configured endpoint/model and produces an inline answer block. It never invokes the command endpoint. Its bounded, session-only conversation renders headings, emphasis, lists and fenced code as escaped React content. Shell code offers Review command, which creates a copilot_draft plan and waits for human confirmation; copying code does not execute it. Existing AI context-sharing settings remain in force. Commands and AI responses share the Terminal feed but carry different badges, status, timing and actions. Output stays monospaced and scrollable; JSON is pretty-printed. Light/dark themes and reduced-motion preferences are preserved, with no keyboard-triggered entrance animations.

Bash working directories now carry across commands and Agent restarts. The command's EXIT trap reports its actual physical cwd over a private Unix descriptor, separately from stdout/stderr, and preserves the exit status. Paths are bounded and canonicalized as directories. The terminal location is separate from the checkpoint workspace root, so navigating with cd does not widen checkpoint file access. A command overriding its EXIT trap or replacing the shell with exec may not report a changed cwd; the last known directory is retained. Shell variables/aliases do not persist and interactive stdin/PTY support is still unfinished. Commands retain their existing 20-second limit and bounded redacted output.

Validation: 38 Agent tests passed, including direct human execution without a plan, profile denial, refusal of AI/remote actors, actor-spoof rejection over a real socket, AI plan approval, cwd with spaces, nonzero exit status, cwd persistence and unchanged checkpoint root. Fifteen frontend tests and three production browser cases passed for manual execution without a dialog, failure/input retention, explicit AI mode, formatted responses, escaped hostile markup and AI review waiting for approval. The eBPF-enabled Agent and production frontend build passed. The native socket fix from the previous section is already built and the GPT desktop app is open against the updated development frontend. A live UI check against the actual local Agent executed printf and pwd directly, returned exit 0, displayed their output in Terminal without a confirmation dialog, and recorded no JavaScript errors. The Warp command block layout was inspected at 1440 × 1000. AI prose/code was also inspected in dark mode with an isolated test-only endpoint response; no mock observations or AI fixtures enter the running app. Feed following now tracks scroll position before new content changes the layout, so new AI blocks remain visible after a long command history while scrolling back remains possible.

---

# Terminal command flow repair (2026-10-16)

The user reported that commands could not be run in the desktop app. A real-Agent reproduction confirmed that the old frontend moved from Terminal to Plans when Run was pressed and stayed on Plans after confirmation, hiding the command output. Commands now remain in Terminal through review, confirmation and completion. The input is retained on cancellation or failure and cleared only after the Agent starts the matching command. Plan-step execution failures are treated as failures even when the confirmation RPC itself succeeds. Submission/confirmation errors are visible inline rather than only in a toast. Running commands, an open review, disconnected/missing services, a root Agent and a read-only execution profile have explicit states and prevent conflicting submissions. Real output is ordered chronologically, split into lines and scrolled into view when blocks change.

The native debug build now prefers this checkout's private .local/state socket after any explicit SYMBIOT_SOCKET override, before considering a system Agent. This prevents a separately launched debug desktop from selecting an older/root system Agent or missing the recently moved GPT Agent. Release builds keep system/runtime socket precedence and do not add a developer checkout path. The launcher's existing-socket check now destroys its probe connection, preventing a rejected duplicate launch from remaining hung on that connection.

Verification: 13 focused frontend tests, four native transport/socket tests, and four production browser interaction tests passed, including a non-terminal guarded-write regression. The production frontend and native debug binary built successfully. A browser test of the desktop human-confirmation protocol against the real GPT Agent ran printf and pwd, received exit 0, displayed real output in Terminal and produced no JavaScript errors. The rebuilt GPT desktop binary was opened using the existing local display environment. No original symbiot process or file was changed.

The command service remains an unprivileged, per-command bash runner: 20-second limit, 32,768-character redacted output, no interactive stdin and no persistent shell state between commands. It is not the native PTY/session implementation in the terminal contract. Commands such as sudo, top, editors and prompt-driven programs still need that implementation. The browser bridge remains an operator and cannot confirm shell execution. The real-Agent UI test forwarded RPC only inside its test process; no human HTTP endpoint or confirmation bypass was added.

---

# Device capture and persistent development state (2026-10-16)

USB and block devices now have a production source in agent/symbiotd/src/devices.rs. A nonblocking NETLINK_KOBJECT_UEVENT listener is bound before the initial sysfs scan. Only kernel-origin datagrams are accepted; parsing, attribute reads, inventory size and per-turn draining are bounded. USB vendor/product/serial/name/interface classes and block disk/partition identifiers are retained for removal events. Startup and resume produce state/inventory records, not fresh plug notifications. Periodic reconciliation recovers current inventory after dropped notifications; loss incidents and source errors reach module health. If the listener cannot open, the source reports degraded sysfs polling rather than pretending kernel capture is active. NIC state and promiscuous flags are checked once per second. Camera/microphone opens remain unimplemented, and physical hotplug latency plus the privileged multi-kernel acceptance suite have not been verified.

Events are redacted by the producer, pass through the normal bounded queue/normalizer/encrypted store/rules/subscription path, and appear with observed names and plain-language descriptions in River and Event stream. River labels device names as Top devices. Settings presents plain-language monitoring coverage, keeping kernel errors and implementation details in the expandable technical report. capture.device.enabled defaults true; false allocates no device listener, and SIGHUP applies that switch to both capture and effective configuration. Network polling also has its own degraded health entry.

Verification: 48 focused Agent tests passed (10 device cases plus config, normalization and tool API regressions), 17 frontend tests passed, and the production build plus a browser acceptance case passed. Cases cover USB add/remove/deduplication, baseline, block partitions, path escape rejection, NIC/promiscuous transitions, pause/resume, metadata redaction and encrypted persistence, source health and readable frontend states. An eBPF-enabled Agent build passed. A live Agent read this machine's actual sysfs and stored 63 baseline device observations; the kernel device listener opened successfully. A separate real-Agent browser check showed device observations in River and capture coverage with no JavaScript errors. Process eBPF attachment is still denied in this environment, so its actual /proc fallback remains visible.

The development launcher now defaults to .local/state inside symbiot-gpt (0700 directory; storage key 0600), ignored by Git. The previous /tmp location did not retain the prior session's development state after the environment reset. The new session's database/key were copied only after its owned Agent stopped, leaving the old temporary files intact. The existing local MMDB and previously approved approximate Kigali origin were restored through audited confirmed setup actions, without another external-IP check. A normal-launcher restart verified the same Agent identity, retained device events, local MMDB, saved origin and valid restored audit chain. The browser session runs at http://127.0.0.1:5183 because this tool environment has no graphical display. The normal launcher now runs with the persistent socket; override SYMBIOT_DEV_DIR or SYMBIOT_SOCKET when needed. The standalone native socket fallback still supports its historical temporary/system locations; the launcher passes the persistent path explicitly.

---

# Globe connection lines and endpoint details (2026-10-15)

The Globe previously received HOME:null unconditionally, so its existing line renderer never ran. It now reads the saved origin from system.status.geo.home. The user approved one external public-IP check; that check ran once, and the address was resolved with the installed local MMDB. Only the approximate label/coordinates/source were saved through a confirmed geo.set_home action in the encrypted Agent workspace. No public-IP discovery loop, online city geocoder or external destination lookup was added. A saved location remains fixed until changed.

geo.lookup is a local read for one supplied IP. geo.set_home validates coordinate ranges, a bounded label and a manual/public_ip source; geo.clear_home removes it. Both writes use the existing confirmation flow. geo.status and system.status expose home. The user can choose a new approximate point directly on the map, review the proposed change, or clear it from Settings. These settings survive an Agent restart without a migration.

Mapped endpoints now connect to the saved computer marker in both map and globe views. From/To details use observed network events and show local addresses and remote ports. Incoming/outgoing direction inferred by the socket poller is labeled as inferred; mixed or missing direction is not rendered as certain outbound traffic. App scopes match exact process identities. Search/location filters affect both lines and destinations. Reduced motion preserves static lines. Lines represent endpoint relationships, not measured network hop routes; private and unknown locations stay listed.

Verification: five focused frontend cases passed for origin bounds, endpoint evidence, inferred/mixed/unknown directions, PID reuse and destination filtering. The backend confirmation/persistence case passed, including rejecting an AI confirmation and invalid coordinates. Tool coverage passed with 45 served tools and zero dangling production calls. The frontend production build and three browser acceptance cases passed: DB-IP attribution, map/globe line rendering and endpoint evidence with reduced motion and filters, and map-point selection waiting for confirmation. A live browser against the real GPT Agent showed 36 mapped endpoint lines, a labeled computer marker and From/To details with no JavaScript errors. The GPT app remains running with the saved origin; temporary verification browsers and servers were stopped.

---

# Installed local GeoIP database and window permissions (2026-10-15)

The user-authorized one-time installation downloaded the October 2026 DB-IP City Lite MMDB directly from https://db-ip.com/db/download/ip-to-city-lite. The extracted file is .local/geo/dbip-city-lite.mmdb (126,998,165 bytes), excluded from Git. Its SHA1 matched the publisher's df17bd24390108ed1d24dcb7718dc60f6b9abd4f; local SOURCE.json records the source, CC BY 4.0 attribution and SHA256. This local data is not part of a checkout or release bundle. No scheduled downloads were added.

The Agent accepts the DB-IP filename alongside existing MaxMind filenames. geo.status and system.status.geo now include provider, database_type, build_epoch and attribution. The app footer links to DB-IP on every screen while this provider is active, and Settings displays the provider. The existing geo.configure plan was explicitly confirmed for the requested setup and returned applied:true. Its directory is persisted in the GPT Agent's encrypted workspace; a full session restart restored it successfully and the audit chain verified.

Verification: four focused GeoIP unit tests passed, including MaxMind compatibility and DB-IP filename/metadata/attribution. The production reader decoded real public-IP records from the installed database and left local/invalid addresses unmapped. The frontend production build and dedicated browser case passed. A separate browser against the real GPT Agent displayed mapped observed destinations and map markers with provider attribution and no JavaScript errors. The GPT desktop session was restarted; temporary test browsers and servers were stopped.

The title bar's Maximize button calls toggleMaximize(), which requires core:window:allow-toggle-maximize independently of the existing maximize/unmaximize permissions. That permission and the Close button's core:window:allow-close permission were added only to the main window capability. No fullscreen behavior or broad window permission grant was introduced.

---

# Grouped app activity and service-backed frontend

## Current behavior (2026-10-15)

All changes remain in symbiot-gpt. The supplied frontend is retained. The Services tree now defaults to Apps + attention, groups installed desktop apps and their helpers, and keeps background programs and system services expandable. Search and the five filters change presentation only. Everything expands the full inventory; network filtering opens matching branches, and nested alerts open their ancestor branches unless explicitly collapsed. Expert is the existing persisted Pro mode value with a clearer display label; it exposes the process hierarchy and technical details. Selection and filters survive mode changes.

Selecting an app shows attributed background activity, destinations and linked open alerts. Show on Globe applies that app's exact process identities; Show all apps removes the scope. Local, mapped, unknown and unattributed destinations remain accessible through the location selector. The list, selected destination details and map markers share the same search/location filter. Scoped destination program labels come only from the requested process identities, even when other apps contacted the same address. A selected app's helpers are refreshed as inventory changes. Ended identities are never matched to a reused PID. Alerts lacking an exact retained event/process identity stay in Home and are counted as unassigned in the tree.

The Agent adds start_ms (boot-relative), owner_uid, executable, asynchronously cached real SHA-256, service unit and available desktop/app-scope metadata. Shared socket ownership is explicitly unattributed. Network close events decrement open connections. Missing hashes stay null and never fold together as a fictitious executable. Agent identity is now generated once and persisted in the encrypted store instead of shared across every install.

network.group_destinations accepts up to 5,000 explicit {pid,start_ms} identities and returns destinations plus retained-session counts. It never accepts a name-only or PID-only match. The local MaxMind reader enriches destination responses; geo.status reports availability, and geo.configure chooses a local directory through a confirmed plan. Supported filenames are GeoLite2-City.mmdb, GeoIP2-City.mmdb or dbip-city-lite.mmdb, optionally a MaxMind ASN database. SYMBIOT_GEO_DIR and enrichment.geo_dir are startup alternatives. The app never downloads a database or sends observed IPs for external lookups automatically. Coordinates are approximate; absent data stays absent. Reader API reference: https://github.com/oschwald/maxminddb-rust.

The previously missing screens now read persisted Agent services: explicit HTTP proxy request history and HTTP header policy toggles; human event labels, bounded JSONL export, local 200-tree training and explicit model activation; unprivileged watched command blocks; checkpoints of Agent policies/rule/Canvas settings or explicit workspace files; and saved event-review routing. Writes use the action planner except human-only labeling of Symbiot's own records. Label batches are atomic, exclude fabricated/missing events, and reject AI actors. Training remains gated at 1,000 labels with at least 256 normal events and saves an inactive model. Its feature schema is desktop-observed-1, not the full planned rarity/GeoIP feature contract. The proxy captures only applications configured to use it; HTTPS CONNECT is tunneled without decryption. Commands are non-interactive, limited to 20 seconds and bounded redacted output, and refuse an arbitrary root shell. File restoration requires a fresh content hash and preserves a pre-restore checkpoint.

Endpoint setup now discovers models on save, displays actual select controls and provides Use selected model. The user's Ollama server returned seven models and answered a harmless test prompt. API keys remain session-only. The endpoint form tests verify discovery, selection, explicit activation and discovery errors.

The launcher builds the process eBPF probes and eBPF-enabled Agent by default; --proc explicitly selects a polling build. Kernel attachment still requires OS privileges. system.capabilities and Settings list documented capture gaps: network remains /proc polling; DNS decoding has no wired payload source, and general syscall, fanotify/file and camera/microphone device-access sources are missing. TLS interception, transparent per-app redirect, interactive PTY, full ML feature/scoring pipeline, privileged firewall helper and remote TLS pairing remain separate unfinished backend capabilities. No screen claims those are active.

## Verification for this change

- Frontend: 873 tests passed across 59 files. Production build and TypeScript checks passed after the final rendering fixes.
- Agent: the full suite passed 330 tests. After the final changes, 23 unit/network tests passed (including the new shared listener/flow regression), plus the exact-identity socket case covering PID reuse, overflowing PIDs, bounded input and scoped program metadata.
- Browser: nine acceptance cases passed, covering all supplied screens in both themes, exact app-to-Globe scope, filtering, keyboard navigation, guarded actions, reconnects and all three AI protocols. One additional populated-service case passed for proxy history, privacy changes, command output, checkpoints, saved models and Canvas, with confirmation still required for writes.
- Live smoke: a separate real Agent returned 308 stable process identities and two attributed destinations; modified start times returned no matches. The read-only service APIs answered successfully. This smoke used its own encrypted state and was stopped afterward.
- Both the nightly eBPF probe build and eBPF-enabled Agent build passed offline. Successful privileged kernel attachment is not claimed in this environment; the active source and fallback reason remain visible in module health.
- Tool coverage passed with zero dangling production calls. Documentation checker printed clean. Git whitespace checks passed. Existing compiler and bundle-size warnings remain.

The dedicated browser configuration uses port 5193 and a production build so it does not disturb the user's native Vite server on 5183 or share its optimizer cache. Tests use explicit fixtures; normal startup never loads them. The populated-page check caught and fixed missing privacy/terminal display fields. Verification logs are under the ignored target/gpt-checks directory.

An already running desktop Agent retains its old executable. Restart the GPT session from app/ with npm run live to load these backend changes. The existing user session was left running; only the isolated verification Agent was stopped.

---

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
- The supplied Settings persist appearance/endpoints and support Ollama, OpenAI-compatible APIs (including named OpenRouter and Groq presets and arbitrary compatible URLs), and Anthropic. Model discovery uses the selected API and supports custom model IDs for servers without discovery. Native HTTP uses the supplied network crate and is registered in Tauri. AI starts disabled. Context is opt-in, secret scans run before requests/display, and the existing native privacy guard scans prompt/answer text. Credentials remain session-only and are excluded from settings exports. Assistant conversations persist locally across pages and app restarts, are isolated by selected computer, and are excluded from settings exports. Native cancellation stops waiting and prevents late results from updating the conversation; the underlying HTTP request may complete or time out.
- The copied daemon now filters tools by actor type while retaining qualified actor identity for audit. A real-socket regression covers human:local-app and operator:dev-bridge. The reload test now waits for a served handshake rather than socket creation before signaling; socket bind occurs before signal handlers are installed.
- The tool-coverage gate recognizes served RPC methods separately from tools, exports descriptors to a fresh temporary directory, and passes with zero dangling production calls.

## Start

From app/, run npm ci once, then npm run live for a desktop window or npm run live:browser for http://127.0.0.1:5183. The launcher builds the Agent, starts it from agent/symbiotd so rules load, waits for its socket, then starts the UI. Native prerequisites are already installed on this machine; the existing SDK fallback is used only if pkg-config cannot find them.

Defaults are .local/state inside symbiot-gpt for persistent, private development state, port 5183 for Vite and port 5184 for the browser bridge. The app identifier is dev.symbiot.gpt. Production/system socket candidates remain supported; SYMBIOT_SOCKET selects an explicit socket. The default development candidate belongs to this copy. The launcher refuses a running Agent on its socket, removes a stale socket, and terminates only its own child process groups on shutdown.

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

Historical limitations below are superseded by Current behavior above. The remaining missing platform services are explicitly enumerated there. Rule enable/disable changes are now persisted; capture toggles remain governed by the execution profile. Plan pause and remote pairing are still unavailable.

The Agent event query is a newest-first window with a tail cursor, not a historical pagination API. The UI retains at most 2,000 events and flags a large recovery gap. It makes no daily-total claim. AI has no Agent audit-ingestion method, so AI calls are not presented as part of that audit chain. Model-generated actions are suggestions and never executed automatically.

The native workspace builds and its tests pass. This task did not automate OS-level titlebar dragging, resizing, tray recovery or a packaged installer. Existing harmless Rust compiler warnings and Vite's large-chunk warning remain.
